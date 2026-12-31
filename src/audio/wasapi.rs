#[cfg(target_os = "windows")]
use crate::audio::converter::{convert_to_stereo_f32, CaptureFormat, SampleFormat};
#[cfg(target_os = "windows")]
use crate::audio::resampler::StereoResampler;
use crate::audio::ring_buffer::AudioRingProducer;
use crate::audio::test_tone::TestToneGenerator;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct TestToneTrigger {
    pending_duration_ms: Arc<Mutex<Option<u32>>>,
}

impl TestToneTrigger {
    pub fn trigger(&self, duration_ms: u32) {
        if let Ok(mut guard) = self.pending_duration_ms.lock() {
            *guard = Some(duration_ms.clamp(100, 5_000));
        }
    }

    pub fn take(&self) -> Option<u32> {
        self.pending_duration_ms
            .lock()
            .ok()
            .and_then(|mut g| g.take())
    }
}

pub struct LocalMuteGuard {
    active: bool,
    #[cfg(target_os = "windows")]
    previous_mute: bool,
}

impl LocalMuteGuard {
    pub fn new(mute_local: bool) -> Self {
        if !mute_local {
            return Self {
                active: false,
                #[cfg(target_os = "windows")]
                previous_mute: false,
            };
        }

        #[cfg(target_os = "windows")]
        {
            match windows_impl::set_default_endpoint_mute(true) {
                Ok(prev) => Self {
                    active: true,
                    previous_mute: prev,
                },
                Err(err) => {
                    tracing::warn!("Could not mute local Windows playback endpoint: {err}");
                    Self {
                        active: false,
                        previous_mute: false,
                    }
                }
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            Self { active: false }
        }
    }

    pub fn is_muting_local(&self) -> bool {
        self.active
    }
}

impl Drop for LocalMuteGuard {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if self.active {
            if let Err(err) = windows_impl::set_default_endpoint_mute(self.previous_mute) {
                tracing::warn!("Failed to restore local Windows playback mute state: {err}");
            }
            self.active = false;
        }
    }
}

pub struct LoopbackCapture {
    stop_flag: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl LoopbackCapture {
    pub fn start(
        producer: AudioRingProducer,
        target_sample_rate: u32,
        tone_trigger: TestToneTrigger,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&stop_flag);

        let join = thread::Builder::new()
            .name("wasapi-loopback".into())
            .spawn(move || {
                #[cfg(target_os = "windows")]
                windows_impl::capture_loop(producer, target_sample_rate, tone_trigger, stop_clone);

                #[cfg(not(target_os = "windows"))]
                non_windows_fallback_loop(producer, target_sample_rate, tone_trigger, stop_clone);
            })
            .ok();

        Self { stop_flag, join }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for LoopbackCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(not(target_os = "windows"))]
fn non_windows_fallback_loop(
    producer: AudioRingProducer,
    target_sample_rate: u32,
    tone_trigger: TestToneTrigger,
    stop_flag: Arc<AtomicBool>,
) {
    let chunk_frames = 352usize;
    let sr = target_sample_rate.max(8_000) as f64;
    let chunk_interval = Duration::from_secs_f64(chunk_frames as f64 / sr);
    let mut active_tone: Option<TestToneGenerator> = None;
    let mut tone_buf = Vec::with_capacity(chunk_frames * 2);
    let silence = vec![0.0f32; chunk_frames * 2];
    let mut next_tick = std::time::Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        if let Some(ms) = tone_trigger.take() {
            active_tone = Some(TestToneGenerator::new(target_sample_rate, ms));
        }
        if let Some(ref mut gen) = active_tone {
            gen.generate_stereo(chunk_frames, &mut tone_buf);
            if !tone_buf.is_empty() {
                producer.push_slice(&tone_buf);
            }
            if gen.is_finished() {
                active_tone = None;
            }
        } else {
            producer.push_slice(&silence);
        }
        next_tick += chunk_interval;
        let now = std::time::Instant::now();
        if next_tick > now {
            thread::sleep(next_tick - now);
        } else if now.saturating_duration_since(next_tick) > Duration::from_millis(100) {
            next_tick = now;
        }
    }
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use super::*;
    use std::ffi::c_void;
    use windows::Win32::Foundation::{BOOL, E_FAIL, RPC_E_CHANGED_MODE};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator,
        MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_E_DEVICE_INVALIDATED,
        AUDCLNT_E_SERVICE_NOT_RUNNING, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
        WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    const WAVE_FORMAT_PCM: u16 = 1;
    const WAVE_FORMAT_IEEE_FLOAT: u16 = 3;
    const WAVE_FORMAT_EXTENSIBLE: u16 = 0xFFFE;
    const MAX_CAPTURE_FRAMES: usize = 48_000;

    const KSDATAFORMAT_SUBTYPE_PCM: windows::core::GUID =
        windows::core::GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);
    const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: windows::core::GUID =
        windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

    struct ComGuard {
        should_uninit: bool,
    }
    impl ComGuard {
        fn init() -> windows::core::Result<Self> {
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            if hr == RPC_E_CHANGED_MODE {
                // Thread already initialized COM in another apartment (e.g. STA);
                // MSDN requires NOT calling CoUninitialize in this case.
                return Ok(Self {
                    should_uninit: false,
                });
            }
            hr.ok()?;
            Ok(Self {
                should_uninit: true,
            })
        }
    }
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }

    pub fn set_default_endpoint_mute(mute: bool) -> windows::core::Result<bool> {
        let _com = ComGuard::init()?;
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let endpoint_vol: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
            let previous = endpoint_vol.GetMute()?.as_bool();
            endpoint_vol.SetMute(BOOL::from(mute), std::ptr::null())?;
            Ok(previous)
        }
    }

    fn parse_capture_format(wf_ptr: *const WAVEFORMATEX) -> Option<CaptureFormat> {
        if wf_ptr.is_null() {
            return None;
        }
        let wf = unsafe { *wf_ptr };
        let fmt = match wf.wFormatTag {
            WAVE_FORMAT_IEEE_FLOAT if wf.wBitsPerSample == 32 => SampleFormat::F32,
            WAVE_FORMAT_PCM if wf.wBitsPerSample == 16 => SampleFormat::I16,
            WAVE_FORMAT_PCM if wf.wBitsPerSample == 32 => SampleFormat::I32,
            WAVE_FORMAT_EXTENSIBLE if wf.cbSize >= 22 => {
                let ext = unsafe { *(wf_ptr as *const WAVEFORMATEXTENSIBLE) };
                let sub = ext.SubFormat;
                if sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT && wf.wBitsPerSample == 32 {
                    SampleFormat::F32
                } else if sub == KSDATAFORMAT_SUBTYPE_PCM && wf.wBitsPerSample == 16 {
                    SampleFormat::I16
                } else if sub == KSDATAFORMAT_SUBTYPE_PCM && wf.wBitsPerSample == 32 {
                    SampleFormat::I32
                } else {
                    return None;
                }
            }
            _ => return None,
        };

        Some(CaptureFormat {
            sample_rate: wf.nSamplesPerSec,
            channels: wf.nChannels,
            format: fmt,
        })
    }

    pub fn capture_loop(
        producer: AudioRingProducer,
        target_sample_rate: u32,
        tone_trigger: TestToneTrigger,
        stop_flag: Arc<AtomicBool>,
    ) {
        let _com = match ComGuard::init() {
            Ok(g) => g,
            Err(err) => {
                tracing::error!("COM initialization failed for WASAPI capture: {err}");
                return;
            }
        };

        let mut stereo_scratch = Vec::<f32>::with_capacity(8192);
        let mut resampled_scratch = Vec::<f32>::with_capacity(8192);
        let mut tone_scratch = Vec::<f32>::with_capacity(2048);
        let mut silence_scratch = vec![0.0f32; 2048];
        let mut active_tone: Option<TestToneGenerator> = None;

        while !stop_flag.load(Ordering::Relaxed) {
            match run_single_wasapi_session(
                &producer,
                target_sample_rate,
                &tone_trigger,
                &stop_flag,
                &mut stereo_scratch,
                &mut resampled_scratch,
                &mut tone_scratch,
                &mut silence_scratch,
                &mut active_tone,
            ) {
                Ok(()) => break,
                Err(err) => {
                    let code = err.code();
                    if code == AUDCLNT_E_DEVICE_INVALIDATED || code == AUDCLNT_E_SERVICE_NOT_RUNNING
                    {
                        tracing::warn!(
                            "WASAPI endpoint changed or interrupted ({err}); re-initializing..."
                        );
                    } else {
                        tracing::error!("WASAPI capture error ({err}); retrying in 500 ms...");
                    }
                    for _ in 0..10 {
                        if stop_flag.load(Ordering::Relaxed) {
                            break;
                        }
                        thread::sleep(Duration::from_millis(50));
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn run_single_wasapi_session(
        producer: &AudioRingProducer,
        target_sample_rate: u32,
        tone_trigger: &TestToneTrigger,
        stop_flag: &Arc<AtomicBool>,
        stereo_scratch: &mut Vec<f32>,
        resampled_scratch: &mut Vec<f32>,
        tone_scratch: &mut Vec<f32>,
        silence_scratch: &mut Vec<f32>,
        active_tone: &mut Option<TestToneGenerator>,
    ) -> windows::core::Result<()> {
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let audio_client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;

            let wf_ptr = audio_client.GetMixFormat()?;
            let capture_fmt = match parse_capture_format(wf_ptr) {
                Some(f) => f,
                None => {
                    CoTaskMemFree(Some(wf_ptr as *const c_void));
                    return Err(windows::core::Error::from(E_FAIL));
                }
            };
            let block_align = (*wf_ptr).nBlockAlign as usize;

            let init_res = audio_client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                200_000,
                0,
                wf_ptr,
                None,
            );
            CoTaskMemFree(Some(wf_ptr as *const c_void));
            init_res?;

            let capture_client: IAudioCaptureClient = audio_client.GetService()?;
            audio_client.Start()?;

            let mut resampler = StereoResampler::new(capture_fmt.sample_rate, target_sample_rate);

            while !stop_flag.load(Ordering::Relaxed) {
                if let Some(ms) = tone_trigger.take() {
                    *active_tone = Some(TestToneGenerator::new(target_sample_rate, ms));
                }

                let mut packet_frames = capture_client.GetNextPacketSize()?;
                if packet_frames == 0 {
                    if let Some(ref mut gen) = active_tone {
                        gen.generate_stereo(352, tone_scratch);
                        if !tone_scratch.is_empty() {
                            producer.push_slice(tone_scratch);
                        }
                        if gen.is_finished() {
                            *active_tone = None;
                        }
                    }
                    thread::sleep(Duration::from_millis(4));
                    continue;
                }

                while packet_frames > 0 && !stop_flag.load(Ordering::Relaxed) {
                    let mut data_ptr: *mut u8 = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut flags = 0u32;

                    capture_client.GetBuffer(
                        &mut data_ptr,
                        &mut num_frames,
                        &mut flags,
                        None,
                        None,
                    )?;

                    let frames = (num_frames as usize).min(MAX_CAPTURE_FRAMES);
                    let is_silent = (flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0;

                    if is_silent || data_ptr.is_null() || block_align == 0 {
                        let needed = frames.saturating_mul(2);
                        if silence_scratch.len() < needed {
                            silence_scratch.resize(needed, 0.0);
                        }
                        resampler.process(&silence_scratch[..needed], resampled_scratch);
                    } else if let Some(total_bytes) = frames.checked_mul(block_align) {
                        let raw_slice = std::slice::from_raw_parts(data_ptr, total_bytes);
                        convert_to_stereo_f32(raw_slice, capture_fmt, stereo_scratch);
                        resampler.process(stereo_scratch, resampled_scratch);
                    } else {
                        resampled_scratch.clear();
                    }

                    capture_client.ReleaseBuffer(num_frames)?;

                    if let Some(ref mut gen) = active_tone {
                        let out_frames = resampled_scratch.len() / 2;
                        if out_frames > 0 {
                            gen.generate_stereo(out_frames, tone_scratch);
                            for (dst, &t) in resampled_scratch.iter_mut().zip(tone_scratch.iter()) {
                                *dst = (*dst + t).clamp(-1.0, 1.0);
                            }
                            if gen.is_finished() {
                                *active_tone = None;
                            }
                        }
                    }

                    if !resampled_scratch.is_empty() {
                        producer.push_slice(resampled_scratch);
                    }

                    packet_frames = capture_client.GetNextPacketSize()?;
                }
            }

            let _ = audio_client.Stop();
            Ok(())
        }
    }
}
