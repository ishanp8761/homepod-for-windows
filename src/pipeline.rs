use crate::audio::converter::{soft_limit_stereo, stereo_f32_to_i16};
use crate::audio::drc::DynamicRangeCompressor;
use crate::audio::dsp::{StereoDsp, EQ_BAND_COUNT};
use crate::audio::ducking::VoiceDucking;
use crate::audio::encoder::AudioEncoder;
use crate::audio::jitter::AdaptiveJitterBuffer;
use crate::audio::meter::{
    analyze_stereo_block, compute_stream_health_score, AtomicStereoMeter, StereoLevel,
};
use crate::audio::ring_buffer::audio_ring_buffer;
use crate::audio::silence_bypass::SilenceFastBypass;
use crate::audio::sleep_timer::{apply_fade_gain, SleepTick, SleepTimer, DEFAULT_FADE_OUT_SECS};
use crate::audio::spatial::StereoWidener;
use crate::audio::standby::{SilenceDetector, StandbyTransition};
use crate::audio::wasapi::{LocalMuteGuard, LoopbackCapture, TestToneTrigger};
use crate::audio::{RAOP_FRAMES_PER_PACKET, STEREO_CHANNELS};
use crate::config::{linear_volume_to_raop_db, AudioMode, CodecPreference};
use crate::logging;
use crate::protocol::discovery::DiscoveredDevice;
use crate::protocol::raop::{RaopError, RaopSession};
use crate::protocol::reconnect::ReconnectController;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting(String),
    Streaming { device_name: String },
    Reconnecting { device_name: String, attempt: u32 },
    Error(String),
}

impl ConnectionState {
    pub fn label(&self) -> String {
        match self {
            Self::Disconnected => "Disconnected".into(),
            Self::Connecting(name) => format!("Connecting to {name}..."),
            Self::Streaming { device_name } => format!("Streaming to {device_name}"),
            Self::Reconnecting {
                device_name,
                attempt,
            } => format!("Reconnecting to {device_name} (attempt {attempt})..."),
            Self::Error(msg) => format!("Error: {msg}"),
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Connecting(_) | Self::Streaming { .. } | Self::Reconnecting { .. }
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct PipelineStats {
    pub packets_sent: u64,
    pub buffer_fill_ms: u32,
    pub overruns: u64,
    pub underruns: u64,
    pub local_muted: bool,
    pub jitter_ms: u32,
    pub retransmits: u64,
    pub peak_l: f32,
    pub peak_r: f32,
    pub clipped: bool,
    pub health_score: u8,
    pub sleep_remaining_secs: Option<u64>,
    pub dsp_bypassed: bool,
}

enum ControlCommand {
    SetVolume {
        volume: f32,
        muted: bool,
    },
    SetLatencyMs(u32),
    SetEq {
        enabled: bool,
        gains_db: [f32; EQ_BAND_COUNT],
    },
    SetBalance(f32),
    SetNightMode(bool),
    SetStereoWidener {
        enabled: bool,
        width: f32,
    },
    SetVoiceDucking {
        enabled: bool,
        voice_active: bool,
    },
    SetAutoJitter(bool),
    SetSleepTimer {
        duration: Option<Duration>,
        fade_out: Duration,
    },
    Flush,
    Stop,
}

pub struct StreamingPipeline {
    state: Arc<Mutex<ConnectionState>>,
    packets_sent: Arc<AtomicU64>,
    buffer_fill_ms: Arc<AtomicU32>,
    jitter_ms: Arc<AtomicU32>,
    target_latency_ms: Arc<AtomicU32>,
    retransmits: Arc<AtomicU64>,
    overruns: Arc<AtomicU64>,
    underruns: Arc<AtomicU64>,
    local_muted: Arc<AtomicBool>,
    meter: Arc<AtomicStereoMeter>,
    sleep_remaining_secs: Arc<AtomicU64>,
    dsp_bypassed: Arc<AtomicBool>,
    tone_trigger: TestToneTrigger,
    cmd_tx: Option<mpsc::Sender<ControlCommand>>,
    worker: Option<JoinHandle<()>>,
}

impl Default for StreamingPipeline {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingPipeline {
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(ConnectionState::Disconnected)),
            packets_sent: Arc::new(AtomicU64::new(0)),
            buffer_fill_ms: Arc::new(AtomicU32::new(0)),
            jitter_ms: Arc::new(AtomicU32::new(0)),
            target_latency_ms: Arc::new(AtomicU32::new(1000)),
            retransmits: Arc::new(AtomicU64::new(0)),
            overruns: Arc::new(AtomicU64::new(0)),
            underruns: Arc::new(AtomicU64::new(0)),
            local_muted: Arc::new(AtomicBool::new(false)),
            meter: Arc::new(AtomicStereoMeter::new()),
            sleep_remaining_secs: Arc::new(AtomicU64::new(0)),
            dsp_bypassed: Arc::new(AtomicBool::new(false)),
            tone_trigger: TestToneTrigger::default(),
            cmd_tx: None,
            worker: None,
        }
    }

    pub fn state(&self) -> ConnectionState {
        self.state
            .lock()
            .map(|g| g.clone())
            .unwrap_or(ConnectionState::Disconnected)
    }

    pub fn stats(&self) -> PipelineStats {
        let overruns = self.overruns.load(Ordering::Relaxed);
        let underruns = self.underruns.load(Ordering::Relaxed);
        let retransmits = self.retransmits.load(Ordering::Relaxed);
        let jitter_ms = self.jitter_ms.load(Ordering::Relaxed);
        let target_latency_ms = self.target_latency_ms.load(Ordering::Relaxed);
        let (peak_l, peak_r, clipped) = self.meter.load();
        let sleep_raw = self.sleep_remaining_secs.load(Ordering::Relaxed);
        PipelineStats {
            packets_sent: self.packets_sent.load(Ordering::Relaxed),
            buffer_fill_ms: self.buffer_fill_ms.load(Ordering::Relaxed),
            overruns,
            underruns,
            local_muted: self.local_muted.load(Ordering::Relaxed),
            jitter_ms,
            retransmits,
            peak_l,
            peak_r,
            clipped,
            health_score: compute_stream_health_score(
                overruns,
                underruns,
                retransmits,
                jitter_ms,
                target_latency_ms,
            ),
            sleep_remaining_secs: (sleep_raw > 0).then_some(sleep_raw),
            dsp_bypassed: self.dsp_bypassed.load(Ordering::Relaxed),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &mut self,
        device: DiscoveredDevice,
        sample_rate: u32,
        codec: CodecPreference,
        latency_ms: u32,
        volume: f32,
        muted: bool,
        audio_mode: AudioMode,
        auto_reconnect: bool,
    ) {
        self.stop();

        let (tx, rx) = mpsc::channel();
        self.cmd_tx = Some(tx);

        let state = Arc::clone(&self.state);
        let packets_sent = Arc::clone(&self.packets_sent);
        let buffer_fill_ms = Arc::clone(&self.buffer_fill_ms);
        let jitter_ms = Arc::clone(&self.jitter_ms);
        let target_latency_ms = Arc::clone(&self.target_latency_ms);
        let retransmits = Arc::clone(&self.retransmits);
        let overruns = Arc::clone(&self.overruns);
        let underruns = Arc::clone(&self.underruns);
        let local_muted = Arc::clone(&self.local_muted);
        let meter = Arc::clone(&self.meter);
        let sleep_remaining_secs = Arc::clone(&self.sleep_remaining_secs);
        let dsp_bypassed = Arc::clone(&self.dsp_bypassed);
        let tone_trigger = self.tone_trigger.clone();

        packets_sent.store(0, Ordering::Relaxed);
        buffer_fill_ms.store(0, Ordering::Relaxed);
        jitter_ms.store(latency_ms, Ordering::Relaxed);
        target_latency_ms.store(latency_ms, Ordering::Relaxed);
        retransmits.store(0, Ordering::Relaxed);
        overruns.store(0, Ordering::Relaxed);
        underruns.store(0, Ordering::Relaxed);
        meter.reset();
        sleep_remaining_secs.store(0, Ordering::Relaxed);
        dsp_bypassed.store(false, Ordering::Relaxed);

        let handle = thread::Builder::new()
            .name("raop-pipeline".into())
            .spawn(move || {
                run_pipeline_worker(
                    device,
                    sample_rate,
                    codec,
                    latency_ms,
                    volume,
                    muted,
                    audio_mode,
                    auto_reconnect,
                    rx,
                    state,
                    packets_sent,
                    buffer_fill_ms,
                    jitter_ms,
                    target_latency_ms,
                    retransmits,
                    overruns,
                    underruns,
                    local_muted,
                    meter,
                    sleep_remaining_secs,
                    dsp_bypassed,
                    tone_trigger,
                );
            })
            .ok();

        self.worker = handle;
    }

    pub fn set_volume(&self, volume: f32, muted: bool) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetVolume { volume, muted });
        }
    }

    pub fn set_latency_ms(&self, latency_ms: u32) {
        self.target_latency_ms.store(latency_ms, Ordering::Relaxed);
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetLatencyMs(latency_ms));
        }
    }

    pub fn set_eq(&self, enabled: bool, gains_db: [f32; EQ_BAND_COUNT]) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetEq { enabled, gains_db });
        }
    }

    pub fn set_balance(&self, balance: f32) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetBalance(balance));
        }
    }

    pub fn set_night_mode(&self, enabled: bool) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetNightMode(enabled));
        }
    }

    pub fn set_stereo_widener(&self, enabled: bool, width: f32) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetStereoWidener { enabled, width });
        }
    }

    pub fn set_voice_ducking(&self, enabled: bool, voice_active: bool) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetVoiceDucking {
                enabled,
                voice_active,
            });
        }
    }

    pub fn set_auto_jitter(&self, auto: bool) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetAutoJitter(auto));
        }
    }

    /// Arms or cancels the sleep timer in minutes with a smooth 30-second fade-out.
    pub fn set_sleep_timer_minutes(&self, minutes: Option<u32>) {
        let duration = minutes
            .filter(|&m| m > 0)
            .map(|m| Duration::from_secs(u64::from(m).saturating_mul(60)));
        self.set_sleep_timer_duration(duration, Duration::from_secs(DEFAULT_FADE_OUT_SECS));
    }

    /// Arms or cancels the sleep timer with an explicit duration and fade-out window.
    pub fn set_sleep_timer_duration(&self, duration: Option<Duration>, fade_out: Duration) {
        if duration.is_none() {
            self.sleep_remaining_secs.store(0, Ordering::Relaxed);
        }
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::SetSleepTimer { duration, fade_out });
        }
    }

    pub fn flush(&self) {
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(ControlCommand::Flush);
        }
    }

    pub fn play_test_tone(&self) {
        self.tone_trigger.trigger(1200);
        logging::record_event(
            "INFO",
            "Test audio chime queued through live streaming pipeline.",
        );
    }

    pub fn stop(&mut self) {
        if let Some(tx) = self.cmd_tx.take() {
            let _ = tx.send(ControlCommand::Stop);
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        if let Ok(mut g) = self.state.lock() {
            if g.is_active() {
                *g = ConnectionState::Disconnected;
            }
        }
        self.local_muted.store(false, Ordering::Relaxed);
        self.meter.reset();
        self.sleep_remaining_secs.store(0, Ordering::Relaxed);
        self.dsp_bypassed.store(false, Ordering::Relaxed);
    }
}

impl Drop for StreamingPipeline {
    fn drop(&mut self) {
        self.stop();
    }
}

struct AudioControls {
    volume: f32,
    muted: bool,
    latency_ms: u32,
    dsp: StereoDsp,
    drc: DynamicRangeCompressor,
    widener: StereoWidener,
    ducking: VoiceDucking,
    sleep_timer: SleepTimer,
    sleep_remaining_out: Arc<AtomicU64>,
    jitter_buf: AdaptiveJitterBuffer,
    jitter_ms_out: Arc<AtomicU32>,
    target_latency_out: Arc<AtomicU32>,
}

impl AudioControls {
    fn apply_dsp_command(&mut self, cmd: ControlCommand) -> Option<ControlCommand> {
        match cmd {
            ControlCommand::SetEq { enabled, gains_db } => {
                self.dsp.set_enabled(enabled);
                self.dsp.set_all_gains_db(gains_db);
                None
            }
            ControlCommand::SetBalance(balance) => {
                self.dsp.set_balance(balance);
                None
            }
            ControlCommand::SetNightMode(enabled) => {
                self.drc.set_enabled(enabled);
                None
            }
            ControlCommand::SetStereoWidener { enabled, width } => {
                self.widener.set_enabled(enabled);
                self.widener.set_width(width);
                None
            }
            ControlCommand::SetVoiceDucking {
                enabled,
                voice_active,
            } => {
                self.ducking.set_enabled(enabled);
                self.ducking.set_voice_active(voice_active);
                None
            }
            ControlCommand::SetAutoJitter(auto) => {
                self.jitter_buf.set_auto_mode(auto);
                if !auto {
                    self.latency_ms = self.jitter_buf.target_ms();
                }
                self.jitter_ms_out
                    .store(self.jitter_buf.target_ms(), Ordering::Relaxed);
                None
            }
            ControlCommand::SetSleepTimer { duration, fade_out } => {
                match duration {
                    Some(dur) if !dur.is_zero() => {
                        self.sleep_timer.arm_duration(dur, fade_out);
                        self.sleep_remaining_out
                            .store(dur.as_secs().max(1), Ordering::Relaxed);
                    }
                    _ => {
                        self.sleep_timer.cancel();
                        self.sleep_remaining_out.store(0, Ordering::Relaxed);
                    }
                }
                None
            }
            other => Some(other),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_pipeline_worker(
    device: DiscoveredDevice,
    sample_rate: u32,
    codec: CodecPreference,
    latency_ms: u32,
    volume: f32,
    muted: bool,
    audio_mode: AudioMode,
    auto_reconnect: bool,
    rx: mpsc::Receiver<ControlCommand>,
    state: Arc<Mutex<ConnectionState>>,
    packets_sent: Arc<AtomicU64>,
    buffer_fill_ms: Arc<AtomicU32>,
    jitter_ms: Arc<AtomicU32>,
    target_latency_ms: Arc<AtomicU32>,
    retransmits: Arc<AtomicU64>,
    overruns: Arc<AtomicU64>,
    underruns: Arc<AtomicU64>,
    local_muted: Arc<AtomicBool>,
    meter: Arc<AtomicStereoMeter>,
    sleep_remaining_secs: Arc<AtomicU64>,
    dsp_bypassed: Arc<AtomicBool>,
    tone_trigger: TestToneTrigger,
) {
    let ring_samples = (sample_rate as usize) * STEREO_CHANNELS * 3;
    let (producer, consumer) = audio_ring_buffer(ring_samples);
    let mut capture = LoopbackCapture::start(producer, sample_rate, tone_trigger);

    let mute_guard = LocalMuteGuard::new(audio_mode == AudioMode::StreamOnly);
    local_muted.store(mute_guard.is_muting_local(), Ordering::Relaxed);

    let mut attempt = 0u32;
    let mut retransmits_base = 0u64;
    let mut reconnect = ReconnectController::default();
    let mut jitter_buf = AdaptiveJitterBuffer::default();
    jitter_buf.set_manual_ms(latency_ms);
    jitter_ms.store(jitter_buf.target_ms(), Ordering::Relaxed);
    let mut controls = AudioControls {
        volume,
        muted,
        latency_ms,
        dsp: StereoDsp::new(sample_rate as f32),
        drc: DynamicRangeCompressor::night_mode(sample_rate as f32),
        widener: StereoWidener::default(),
        ducking: VoiceDucking::default(),
        sleep_timer: SleepTimer::new(),
        sleep_remaining_out: Arc::clone(&sleep_remaining_secs),
        jitter_buf,
        jitter_ms_out: jitter_ms,
        target_latency_out: target_latency_ms,
    };
    let mut standby = SilenceDetector::new(
        crate::audio::standby::DEFAULT_SILENCE_THRESHOLD_RMS,
        Duration::from_secs(crate::audio::standby::DEFAULT_STANDBY_TIMEOUT_SECS),
        sample_rate,
    );
    let mut silence_bypass = SilenceFastBypass::default();
    let mut encoder = AudioEncoder::new(codec, sample_rate);
    let packet_samples = RAOP_FRAMES_PER_PACKET * STEREO_CHANNELS;
    let mut f32_frame = vec![0.0f32; packet_samples];
    let mut i16_frame = Vec::with_capacity(packet_samples);
    let mut encoded_buf = Vec::with_capacity(2048);

    let packet_interval =
        Duration::from_secs_f64(RAOP_FRAMES_PER_PACKET as f64 / sample_rate as f64);

    loop {
        if attempt == 0 {
            set_state(&state, ConnectionState::Connecting(device.name.clone()));
            logging::record_event(
                "INFO",
                format!(
                    "Connecting to {} ({}:{}) via RAOP ({:?}, {} Hz)...",
                    device.name, device.host, device.port, codec, sample_rate
                ),
            );
        } else {
            set_state(
                &state,
                ConnectionState::Reconnecting {
                    device_name: device.name.clone(),
                    attempt,
                },
            );
            logging::record_event(
                "WARN",
                format!("Reconnect attempt {attempt} to {}...", device.name),
            );
        }

        let init_db = linear_volume_to_raop_db(controls.volume, controls.muted);
        let mut session = match RaopSession::connect(
            &device.host,
            device.port,
            sample_rate,
            codec,
            controls.latency_ms,
            init_db,
        ) {
            Ok(s) => s,
            Err(err) => {
                let is_auth_block = matches!(err, RaopError::AuthOrAirPlay2Required { .. });
                logging::record_event("ERROR", format!("Connection failed: {err}"));
                if !auto_reconnect || is_auth_block {
                    set_state(&state, ConnectionState::Error(err.to_string()));
                    break;
                }
                attempt = attempt.saturating_add(1);
                let backoff = reconnect.next_backoff();
                if wait_or_stop(&rx, backoff, &mut controls) {
                    set_state(&state, ConnectionState::Disconnected);
                    break;
                }
                continue;
            }
        };

        attempt = 0;
        reconnect.record_heartbeat_ok();
        silence_bypass.reset();
        // Discard stale audio captured during the TCP/RTSP handshake so playback starts with minimal lag.
        consumer.clear();
        set_state(
            &state,
            ConnectionState::Streaming {
                device_name: device.name.clone(),
            },
        );
        logging::record_event("INFO", format!("Streaming active to {}", device.name));

        let mut next_tick = Instant::now();
        let mut should_exit = false;
        let mut stream_err: Option<String> = None;

        'stream: loop {
            let mut pending_volume: Option<(f32, bool)> = None;
            while let Ok(cmd) = rx.try_recv() {
                if let Some(remaining) = controls.apply_dsp_command(cmd) {
                    match remaining {
                        ControlCommand::SetVolume {
                            volume: v,
                            muted: m,
                        } => {
                            controls.volume = v;
                            controls.muted = m;
                            pending_volume = Some((v, m));
                        }
                        ControlCommand::SetLatencyMs(ms) => {
                            controls.latency_ms = ms;
                            controls.jitter_buf.set_manual_ms(ms);
                            controls.target_latency_out.store(ms, Ordering::Relaxed);
                            controls
                                .jitter_ms_out
                                .store(controls.jitter_buf.target_ms(), Ordering::Relaxed);
                            session.update_latency_ms(sample_rate, controls.latency_ms);
                        }
                        ControlCommand::Flush => {
                            consumer.clear();
                            controls.dsp.reset_state();
                            controls.drc.reset();
                            silence_bypass.reset();
                            let _ = session.flush();
                        }
                        ControlCommand::Stop => {
                            should_exit = true;
                            break 'stream;
                        }
                        _ => {}
                    }
                } else {
                    session.update_latency_ms(sample_rate, controls.latency_ms);
                }
            }

            if let Some((v, m)) = pending_volume {
                let db = linear_volume_to_raop_db(v, m);
                if let Err(err) = session.set_volume_db(db) {
                    stream_err = Some(err.to_string());
                    break 'stream;
                }
            }

            let now = Instant::now();
            if next_tick > now {
                let wait = (next_tick - now).min(Duration::from_millis(2));
                thread::sleep(wait);
                continue;
            }
            let wake_jitter_ms = now.saturating_duration_since(next_tick).as_secs_f32() * 1000.0;
            let adaptive_target = controls.jitter_buf.observe_jitter_ms(wake_jitter_ms);
            controls
                .jitter_ms_out
                .store(adaptive_target, Ordering::Relaxed);
            if controls.jitter_buf.is_auto_mode()
                && adaptive_target.abs_diff(controls.latency_ms) >= 25
            {
                controls.latency_ms = adaptive_target;
                session.update_latency_ms(sample_rate, controls.latency_ms);
            }

            next_tick += packet_interval;
            if now.saturating_duration_since(next_tick) > Duration::from_millis(200) {
                next_tick = now + packet_interval;
            }

            let avail = consumer.available_read();
            let fill_ms =
                ((avail / STEREO_CHANNELS) as u64 * 1000 / sample_rate.max(1) as u64) as u32;
            buffer_fill_ms.store(fill_ms, Ordering::Relaxed);
            overruns.store(consumer.overruns(), Ordering::Relaxed);
            underruns.store(consumer.underruns(), Ordering::Relaxed);

            let max_backlog_samples = ((sample_rate as usize) * (controls.latency_ms as usize)
                / 1000)
                .max(RAOP_FRAMES_PER_PACKET * 4)
                * STEREO_CHANNELS;
            if avail > max_backlog_samples.saturating_mul(2) {
                let excess = avail.saturating_sub(max_backlog_samples);
                let aligned = excess - (excess % STEREO_CHANNELS);
                consumer.skip(aligned);
            }

            let read = consumer.pop_slice(&mut f32_frame);
            if read < packet_samples {
                f32_frame[read..].fill(0.0);
            }

            // Track silence for auto-standby logging without allocating.
            match standby.feed_interleaved_stereo(&f32_frame) {
                StandbyTransition::EnterStandby => {
                    logging::record_event("INFO", "Auto-standby threshold reached (30s silence).");
                }
                StandbyTransition::ResumeAudio => {
                    logging::record_event("INFO", "Audio resumed from standby.");
                }
                StandbyTransition::None => {}
            }

            // Poll sleep timer for bedtime fade-out and clean auto-disconnect.
            let sleep_gain = match controls.sleep_timer.poll() {
                SleepTick::Inactive => {
                    sleep_remaining_secs.store(0, Ordering::Relaxed);
                    1.0
                }
                SleepTick::Active {
                    gain,
                    remaining_secs,
                } => {
                    sleep_remaining_secs.store(remaining_secs.max(1), Ordering::Relaxed);
                    gain
                }
                SleepTick::Expired => {
                    sleep_remaining_secs.store(0, Ordering::Relaxed);
                    logging::record_event(
                        "INFO",
                        "Sleep timer finished — stopping stream cleanly.",
                    );
                    should_exit = true;
                    break 'stream;
                }
            };

            // Silence Fast-Bypass: skip DSP filters completely during idle silence, waking in 0 ms.
            if silence_bypass.observe_block(&f32_frame) {
                dsp_bypassed.store(true, Ordering::Relaxed);
                meter.store(StereoLevel::default());
            } else {
                dsp_bypassed.store(false, Ordering::Relaxed);
                // Zero-allocation real-time DSP chain + transparent soft-knee limiter.
                controls.dsp.process_interleaved_stereo(&mut f32_frame);
                controls.drc.process_interleaved_stereo(&mut f32_frame);
                controls.widener.process_interleaved_stereo(&mut f32_frame);
                controls.ducking.process_interleaved_stereo(&mut f32_frame);
                soft_limit_stereo(&mut f32_frame);
                if sleep_gain < 1.0 {
                    apply_fade_gain(&mut f32_frame, sleep_gain);
                }
                meter.store(analyze_stereo_block(&f32_frame));
            }

            stereo_f32_to_i16(&f32_frame, &mut i16_frame);
            encoder.encode_packet(&i16_frame, &mut encoded_buf);

            if let Err(err) = session.send_audio_frame(&encoded_buf) {
                stream_err = Some(err.to_string());
                break 'stream;
            }
            retransmits.store(
                retransmits_base.saturating_add(session.retransmits_sent()),
                Ordering::Relaxed,
            );
            reconnect.record_heartbeat_ok();
            packets_sent.fetch_add(1, Ordering::Relaxed);
        }

        retransmits_base = retransmits_base.saturating_add(session.retransmits_sent());
        session.teardown();

        if should_exit {
            set_state(&state, ConnectionState::Disconnected);
            logging::record_event("INFO", "Streaming stopped cleanly.");
            break;
        }

        if let Some(err_msg) = stream_err {
            logging::record_event("WARN", format!("Stream interrupted: {err_msg}"));
            if !auto_reconnect {
                set_state(&state, ConnectionState::Error(err_msg));
                break;
            }
            attempt = attempt.saturating_add(1);
            let backoff = reconnect.next_backoff();
            if wait_or_stop(&rx, backoff, &mut controls) {
                set_state(&state, ConnectionState::Disconnected);
                break;
            }
        }
    }

    drop(mute_guard);
    local_muted.store(false, Ordering::Relaxed);
    meter.reset();
    sleep_remaining_secs.store(0, Ordering::Relaxed);
    dsp_bypassed.store(false, Ordering::Relaxed);
    capture.stop();
}

fn set_state(state: &Arc<Mutex<ConnectionState>>, next: ConnectionState) {
    if let Ok(mut guard) = state.lock() {
        *guard = next;
    }
}

fn wait_or_stop(
    rx: &mpsc::Receiver<ControlCommand>,
    duration: Duration,
    controls: &mut AudioControls,
) -> bool {
    let deadline = Instant::now() + duration;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return false;
        }
        match rx.recv_timeout(remaining) {
            Ok(cmd) => {
                if let Some(rest) = controls.apply_dsp_command(cmd) {
                    match rest {
                        ControlCommand::Stop => return true,
                        ControlCommand::SetVolume {
                            volume: v,
                            muted: m,
                        } => {
                            controls.volume = v;
                            controls.muted = m;
                        }
                        ControlCommand::SetLatencyMs(ms) => {
                            controls.latency_ms = ms;
                            controls.jitter_buf.set_manual_ms(ms);
                            controls.target_latency_out.store(ms, Ordering::Relaxed);
                            controls
                                .jitter_ms_out
                                .store(controls.jitter_buf.target_ms(), Ordering::Relaxed);
                        }
                        ControlCommand::Flush => {
                            controls.dsp.reset_state();
                            controls.drc.reset();
                        }
                        _ => {}
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return true,
            Err(mpsc::RecvTimeoutError::Timeout) => return false,
        }
    }
}
