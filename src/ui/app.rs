use crate::config::{
    AppConfig, AudioMode, CodecPreference, LatencyPreset, ProtocolMode, SavedDevice, ThemeMode,
    MAX_LATENCY_MS, MIN_LATENCY_MS,
};
use crate::i18n::Language;
use crate::logging::{self, DiagnosticSummary};
use crate::pipeline::{ConnectionState, StreamingPipeline};
use crate::platform::{
    autostart, firewall,
    hotkey::HotkeyHandle,
    tray::{SystemTray, TrayAction},
};
use crate::profiles::AudioProfile;
use crate::protocol::discovery::{
    manual_device, DiscoveredDevice, DiscoveryManager, ProtocolCapability,
};
use crate::protocol::network::vpn_hint_for_host;
use crate::protocol::probe::{probe_speaker, ProbeStatus};
use crate::ui::theme::{apply_theme, card_frame, install_fallback_fonts};
use egui::{Color32, RichText};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Speakers,
    AudioAndLatency,
    WindowsAndFirewall,
    Diagnostics,
}

pub struct HomePodApp {
    config: AppConfig,
    discovery: DiscoveryManager,
    pipeline: StreamingPipeline,
    tray: Option<SystemTray>,
    hotkey: Option<HotkeyHandle>,
    active_tab: ActiveTab,
    selected_device: Option<DiscoveredDevice>,
    manual_host: String,
    manual_port: String,
    manual_label: String,
    manual_error: Option<String>,
    probe_in_flight: bool,
    probe_result: Arc<Mutex<Option<ProbeStatus>>>,
    last_probe_status: Option<String>,
    sleep_timer_minutes: Option<u32>,
    firewall_installed: bool,
    status_toast: Option<String>,
    allow_close: bool,
    eq_enabled: bool,
    eq_gains_db: [f32; crate::audio::dsp::EQ_BAND_COUNT],
    balance: f32,
    night_mode_drc: bool,
    widener_enabled: bool,
    widener_width: f32,
    voice_ducking_enabled: bool,
    auto_jitter: bool,
}

impl HomePodApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        icon_rgba: Vec<u8>,
        icon_w: u32,
        icon_h: u32,
    ) -> Self {
        Self::new_with_connect(cc, icon_rgba, icon_w, icon_h, None)
    }

    pub fn new_with_connect(
        cc: &eframe::CreationContext<'_>,
        icon_rgba: Vec<u8>,
        icon_w: u32,
        icon_h: u32,
        initial_connect: Option<(String, u16)>,
    ) -> Self {
        let mut config = AppConfig::load();
        config.start_with_windows = autostart::is_start_with_windows_enabled();
        apply_theme(&cc.egui_ctx, config.theme);
        install_fallback_fonts(&cc.egui_ctx);

        let tray = match SystemTray::init(icon_rgba, icon_w, icon_h) {
            Ok(t) => Some(t),
            Err(err) => {
                logging::record_event("WARN", format!("System tray unavailable: {err}"));
                None
            }
        };

        let hotkey = match HotkeyHandle::register_default() {
            Ok(h) => {
                logging::record_event(
                    "INFO",
                    format!("Global hotkey registered: {}", h.description()),
                );
                Some(h)
            }
            Err(err) => {
                logging::record_event("WARN", err);
                None
            }
        };

        let selected_device = config.last_device.as_ref().map(|d| DiscoveredDevice {
            id: d
                .device_id
                .clone()
                .unwrap_or_else(|| format!("saved:{}:{}", d.host, d.port)),
            name: d.name.clone(),
            model: d.model.clone(),
            host: d.host.clone(),
            port: d.port,
            requires_password: false,
            capability: ProtocolCapability::ManualUnknown,
            is_manual: false,
        });

        let firewall_installed = firewall::check_rule_exists();

        logging::record_event(
            "INFO",
            format!(
                "HomePod for Windows v{} initialized (local-only, zero telemetry).",
                env!("CARGO_PKG_VERSION")
            ),
        );

        let mut app = Self {
            config,
            discovery: DiscoveryManager::start(),
            pipeline: StreamingPipeline::new(),
            tray,
            hotkey,
            active_tab: ActiveTab::Speakers,
            selected_device,
            manual_host: String::new(),
            manual_port: "5000".to_string(),
            manual_label: String::new(),
            manual_error: None,
            probe_in_flight: false,
            probe_result: Arc::new(Mutex::new(None)),
            last_probe_status: None,
            sleep_timer_minutes: None,
            firewall_installed,
            status_toast: None,
            allow_close: false,
            eq_enabled: false,
            eq_gains_db: [0.0; crate::audio::dsp::EQ_BAND_COUNT],
            balance: 0.0,
            night_mode_drc: false,
            widener_enabled: false,
            widener_width: 1.0,
            voice_ducking_enabled: false,
            auto_jitter: true,
        };

        if let Some((host, port)) = initial_connect {
            match manual_device(&host, port, None) {
                Ok(dev) => app.connect_device(dev),
                Err(err) => {
                    logging::record_event("WARN", format!("--connect target rejected: {err}"));
                    app.manual_error = Some(err);
                }
            }
        } else if app.config.auto_connect_on_launch {
            if let Some(dev) = app.selected_device.clone() {
                app.connect_device(dev);
            }
        }

        app
    }

    fn connect_device(&mut self, dev: DiscoveredDevice) {
        let prev = self.config.remembered_device(&dev.host, dev.port).cloned();
        if let Some(ref saved_prev) = prev {
            if let Some(vol) = saved_prev.preferred_volume {
                self.config.set_volume(vol);
            }
        }
        let latency_offset_ms = prev.as_ref().map(|d| d.latency_offset_ms).unwrap_or(0);
        let effective_latency_ms = (self.config.latency_ms as i32)
            .saturating_add(latency_offset_ms)
            .clamp(MIN_LATENCY_MS as i32, MAX_LATENCY_MS as i32)
            as u32;

        self.selected_device = Some(dev.clone());
        let saved = SavedDevice {
            name: dev.name.clone(),
            host: dev.host.clone(),
            port: dev.port,
            model: dev.model.clone(),
            device_id: Some(dev.id.clone()),
            latency_offset_ms,
            preferred_volume: Some(self.config.volume),
            protocol_mode: prev
                .as_ref()
                .map(|d| d.protocol_mode)
                .unwrap_or(ProtocolMode::Auto),
            last_working_protocol: prev.and_then(|d| d.last_working_protocol),
        };
        self.config.last_device = Some(saved.clone());
        self.config.remember_device(saved);
        let _ = self.config.save();

        self.pipeline.start(
            dev,
            self.config.target_sample_rate,
            self.config.codec,
            effective_latency_ms,
            self.config.volume,
            self.config.muted,
            self.config.audio_mode,
            self.config.auto_reconnect,
        );
        self.pipeline.set_auto_jitter(self.auto_jitter);
        self.pipeline.set_eq(self.eq_enabled, self.eq_gains_db);
        self.pipeline.set_balance(self.balance);
        self.pipeline.set_night_mode(self.night_mode_drc);
        self.pipeline
            .set_stereo_widener(self.widener_enabled, self.widener_width);
        self.pipeline
            .set_voice_ducking(self.voice_ducking_enabled, false);
        if self.sleep_timer_minutes.is_some() {
            self.pipeline
                .set_sleep_timer_minutes(self.sleep_timer_minutes);
        }
    }

    fn apply_audio_profile(&mut self, profile: AudioProfile) {
        self.config.set_custom_latency_ms(profile.latency_ms);
        self.eq_enabled = profile.eq_enabled;
        self.eq_gains_db = profile.eq_gains_db;
        self.night_mode_drc = profile.night_mode_drc;
        self.widener_enabled = profile.stereo_widener;
        self.widener_width = profile.stereo_width;

        self.pipeline.set_latency_ms(self.config.latency_ms);
        self.pipeline.set_eq(self.eq_enabled, self.eq_gains_db);
        self.pipeline.set_night_mode(self.night_mode_drc);
        self.pipeline
            .set_stereo_widener(self.widener_enabled, self.widener_width);
        let _ = self.config.save();
        self.status_toast = Some(format!("Applied preset: {}", profile.name));
    }

    fn start_probe(&mut self, host: String, port: u16) {
        if self.probe_in_flight {
            return;
        }
        self.probe_in_flight = true;
        self.last_probe_status = Some("Probing speaker...".into());
        let out = Arc::clone(&self.probe_result);
        thread::spawn(move || {
            let status = probe_speaker(&host, port, Duration::from_millis(1500));
            if let Ok(mut guard) = out.lock() {
                *guard = Some(status);
            }
        });
    }

    fn toggle_connect(&mut self) {
        if self.pipeline.state().is_active() {
            self.pipeline.stop();
        } else if let Some(dev) = self.selected_device.clone() {
            self.connect_device(dev);
        } else if let Some(first) = self.discovery.snapshot().into_iter().next() {
            self.connect_device(first);
        }
    }

    fn toggle_mute(&mut self) {
        self.config.muted = !self.config.muted;
        self.pipeline
            .set_volume(self.config.volume, self.config.muted);
        let _ = self.config.save();
    }

    fn poll_background_events(&mut self, ctx: &egui::Context) {
        let mut tray_actions = Vec::new();
        if let Some(ref tray) = self.tray {
            while let Some(action) = tray.poll_action() {
                tray_actions.push(action);
            }
        }
        for action in tray_actions {
            match action {
                TrayAction::Open => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayAction::ToggleConnect => self.toggle_connect(),
                TrayAction::ToggleMute => self.toggle_mute(),
                TrayAction::Exit => {
                    self.pipeline.stop();
                    self.allow_close = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        let hotkey_triggered = self
            .hotkey
            .as_ref()
            .map(|hk| hk.poll_triggered())
            .unwrap_or(false);
        if hotkey_triggered {
            self.toggle_mute();
            self.status_toast = Some(if self.config.muted {
                "Muted via global hotkey".into()
            } else {
                "Unmuted via global hotkey".into()
            });
        }

        let completed_probe = self.probe_result.lock().ok().and_then(|mut g| g.take());
        if let Some(status) = completed_probe {
            self.probe_in_flight = false;
            let summary = status.summary();
            logging::record_event("INFO", format!("Speaker probe: {summary}"));
            self.last_probe_status = Some(summary);
        }
    }
}

impl eframe::App for HomePodApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background_events(ctx);

        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if self.config.minimize_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                self.pipeline.stop();
            }
        }

        let repaint_interval = if self.pipeline.state().is_active() || self.probe_in_flight {
            Duration::from_millis(120)
        } else {
            Duration::from_millis(400)
        };
        ctx.request_repaint_after(repaint_interval);

        let conn_state = self.pipeline.state();
        let stats = self.pipeline.stats();
        let t = self.config.language.strings();

        egui::TopBottomPanel::top("header_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("HomePod for Windows").strong());
                ui.add_space(8.0);
                let (dot_color, status_text) = match &conn_state {
                    ConnectionState::Streaming { .. } => {
                        (Color32::from_rgb(52, 199, 89), conn_state.label())
                    }
                    ConnectionState::Connecting(_) | ConnectionState::Reconnecting { .. } => {
                        (Color32::from_rgb(255, 159, 10), conn_state.label())
                    }
                    ConnectionState::Error(_) => {
                        (Color32::from_rgb(255, 69, 58), t.connection_error.into())
                    }
                    ConnectionState::Disconnected => (Color32::GRAY, t.disconnected.into()),
                };
                ui.colored_label(dot_color, format!("● {status_text}"));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let next_theme = match self.config.theme {
                        ThemeMode::Dark => (t.theme_light, ThemeMode::Light),
                        ThemeMode::Light => (t.theme_dark, ThemeMode::Dark),
                        ThemeMode::System => (t.theme_dark, ThemeMode::Dark),
                    };
                    if ui
                        .small_button(format!("{}: {}", t.theme_label, next_theme.0))
                        .clicked()
                    {
                        self.config.theme = next_theme.1;
                        apply_theme(ctx, self.config.theme);
                        let _ = self.config.save();
                    }

                    egui::ComboBox::from_id_salt("language_selector")
                        .selected_text(self.config.language.native_name())
                        .width(96.0)
                        .show_ui(ui, |ui| {
                            for lang in Language::ALL {
                                if ui
                                    .selectable_value(
                                        &mut self.config.language,
                                        lang,
                                        lang.native_name(),
                                    )
                                    .clicked()
                                {
                                    let _ = self.config.save();
                                }
                            }
                        });
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.active_tab, ActiveTab::Speakers, t.tab_speakers);
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::AudioAndLatency,
                    t.tab_audio,
                );
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::WindowsAndFirewall,
                    t.tab_windows,
                );
                ui.selectable_value(
                    &mut self.active_tab,
                    ActiveTab::Diagnostics,
                    t.tab_diagnostics,
                );
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("footer_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t.footer_text).small().weak());
                if let Some(ref toast) = self.status_toast {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(toast).small());
                    });
                }
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if let ConnectionState::Error(ref err_msg) = conn_state {
                    card_frame(ui).show(ui, |ui| {
                        ui.colored_label(
                            Color32::from_rgb(255, 99, 90),
                            RichText::new(t.connection_notice).strong(),
                        );
                        ui.label(err_msg);
                    });
                    ui.add_space(10.0);
                }

                match self.active_tab {
                    ActiveTab::Speakers => self.render_speakers_tab(ui, &conn_state, &stats),
                    ActiveTab::AudioAndLatency => self.render_audio_tab(ui, &conn_state),
                    ActiveTab::WindowsAndFirewall => self.render_windows_tab(ui),
                    ActiveTab::Diagnostics => self.render_diagnostics_tab(ctx, ui, &stats),
                }
            });
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.pipeline.stop();
        let _ = self.config.save();
    }
}

impl HomePodApp {
    fn render_speakers_tab(
        &mut self,
        ui: &mut egui::Ui,
        conn_state: &ConnectionState,
        stats: &crate::pipeline::PipelineStats,
    ) {
        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new("Protocol Compatibility (AirPlay / RAOP)").strong());
            ui.label(
                "This MIT-licensed v1.5.0 release implements standard AirPlay 1 / RAOP (RTSP + RTP/UDP + ALAC/PCM) with a dual AirPlay 2 coordinator and automatic fallback. \
                 AirPlay 1/RAOP receivers (Shairport Sync, AirPort Express, compatible speakers) work directly. \
                 Modern HomePod / HomePod mini firmware may require AirPlay 2 HomeKit/FairPlay authentication and reject legacy RAOP.",
            );
        });
        ui.add_space(10.0);

        let t = self.config.language.strings();
        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut vol = self.config.volume;
                let max_cap = self.config.max_volume_cap;
                let mute_label = if self.config.muted { t.unmute } else { t.mute };
                if ui.button(mute_label).clicked() {
                    self.toggle_mute();
                }
                ui.label(t.volume);
                if ui.small_button("-").clicked() {
                    self.config.nudge_volume(-0.05);
                    if let Some(ref dev) = self.selected_device {
                        self.config.update_remembered_volume(
                            &dev.host,
                            dev.port,
                            self.config.volume,
                        );
                    }
                    self.pipeline
                        .set_volume(self.config.volume, self.config.muted);
                    let _ = self.config.save();
                }
                let vol_resp = ui.add(egui::Slider::new(&mut vol, 0.0..=max_cap).show_value(false));
                if vol_resp.changed() {
                    self.config.set_volume(vol);
                    if let Some(ref dev) = self.selected_device {
                        self.config.update_remembered_volume(
                            &dev.host,
                            dev.port,
                            self.config.volume,
                        );
                    }
                    self.pipeline
                        .set_volume(self.config.volume, self.config.muted);
                }
                if vol_resp.drag_stopped() {
                    let _ = self.config.save();
                }
                if ui.small_button("+").clicked() {
                    self.config.nudge_volume(0.05);
                    if let Some(ref dev) = self.selected_device {
                        self.config.update_remembered_volume(
                            &dev.host,
                            dev.port,
                            self.config.volume,
                        );
                    }
                    self.pipeline
                        .set_volume(self.config.volume, self.config.muted);
                    let _ = self.config.save();
                }
                let cap_note = if max_cap < 0.995 {
                    format!(
                        "{}% (cap {}%)",
                        (self.config.volume * 100.0).round() as u32,
                        (max_cap * 100.0).round() as u32
                    )
                } else {
                    format!("{}%", (self.config.volume * 100.0).round() as u32)
                };
                ui.label(cap_note);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(conn_state.is_active(), egui::Button::new(t.test_audio))
                        .on_hover_text("Play a stereo chime through the live streaming pipeline")
                        .clicked()
                    {
                        self.pipeline.play_test_tone();
                        self.status_toast = Some("Playing test tone through pipeline...".into());
                    }
                    if conn_state.is_active() && ui.button(t.disconnect).clicked() {
                        self.pipeline.stop();
                    }
                });
            });

            if conn_state.is_active() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("L").small().weak());
                    ui.add(
                        egui::ProgressBar::new(stats.peak_l.clamp(0.0, 1.0))
                            .desired_width(90.0)
                            .desired_height(8.0),
                    );
                    ui.label(RichText::new("R").small().weak());
                    ui.add(
                        egui::ProgressBar::new(stats.peak_r.clamp(0.0, 1.0))
                            .desired_width(90.0)
                            .desired_height(8.0),
                    );
                    if stats.clipped {
                        ui.colored_label(
                            Color32::from_rgb(255, 69, 58),
                            RichText::new("CLIP").small().strong(),
                        );
                    }
                    if stats.dsp_bypassed {
                        ui.label(RichText::new("• DSP Idle").small().weak());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let health_color = if stats.health_score >= 90 {
                            Color32::from_rgb(52, 199, 89)
                        } else if stats.health_score >= 70 {
                            Color32::from_rgb(255, 159, 10)
                        } else {
                            Color32::from_rgb(255, 69, 58)
                        };
                        ui.colored_label(
                            health_color,
                            RichText::new(format!("Health {}/100", stats.health_score))
                                .small()
                                .strong(),
                        );
                    });
                });
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Sleep Timer:").small().weak());
                for (label, mins) in [
                    ("Off", None),
                    ("15m", Some(15)),
                    ("30m", Some(30)),
                    ("60m", Some(60)),
                ] {
                    if ui
                        .selectable_label(self.sleep_timer_minutes == mins, label)
                        .clicked()
                    {
                        self.sleep_timer_minutes = mins;
                        self.pipeline.set_sleep_timer_minutes(mins);
                        self.status_toast = Some(match mins {
                            Some(m) => format!("Sleep timer armed: {m} min (30s fade-out)."),
                            None => "Sleep timer cancelled.".into(),
                        });
                    }
                }
                if let Some(secs) = stats.sleep_remaining_secs {
                    let mm = secs / 60;
                    let ss = secs % 60;
                    ui.label(RichText::new(format!("({mm}:{ss:02} left)")).small().weak());
                }
            });
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.discovered_speakers).strong());
            ui.add_space(6.0);

            let devices = self.discovery.snapshot();
            if devices.is_empty() {
                ui.label(RichText::new(t.scanning_hint).weak());
            } else {
                for dev in devices {
                    let is_selected = self
                        .selected_device
                        .as_ref()
                        .map(|s| s.host == dev.host && s.port == dev.port)
                        .unwrap_or(false);

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&dev.name).strong());
                            ui.label(
                                RichText::new(format!(
                                    "{} • {}:{} • {}",
                                    dev.model,
                                    dev.host,
                                    dev.port,
                                    dev.capability.badge()
                                ))
                                .small()
                                .weak(),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let label = if is_selected && conn_state.is_active() {
                                t.disconnect
                            } else {
                                t.connect
                            };
                            if ui.button(label).clicked() {
                                if is_selected && conn_state.is_active() {
                                    self.pipeline.stop();
                                } else {
                                    self.connect_device(dev.clone());
                                }
                            }
                        });
                    });
                    ui.separator();
                }
            }
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.manual_ip).strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t.ip_host);
                ui.add(
                    egui::TextEdit::singleline(&mut self.manual_host)
                        .hint_text("192.168.1.50")
                        .desired_width(130.0),
                );
                ui.label(t.port);
                ui.add(
                    egui::TextEdit::singleline(&mut self.manual_port)
                        .hint_text("5000")
                        .desired_width(54.0),
                );
                ui.label(t.name);
                ui.add(
                    egui::TextEdit::singleline(&mut self.manual_label)
                        .hint_text(t.optional)
                        .desired_width(96.0),
                );
                if ui
                    .add_enabled(
                        !self.probe_in_flight,
                        egui::Button::new(if self.probe_in_flight {
                            "Testing..."
                        } else {
                            "Test Connection"
                        }),
                    )
                    .clicked()
                {
                    match self.manual_port.trim().parse::<u16>() {
                        Ok(port) => {
                            self.manual_error = None;
                            self.start_probe(self.manual_host.trim().to_string(), port);
                        }
                        Err(_) => {
                            self.manual_error =
                                Some("Port must be a valid number (1-65535).".into());
                        }
                    }
                }
                if ui.button(t.connect).clicked() {
                    match self.manual_port.trim().parse::<u16>() {
                        Ok(port) => {
                            match manual_device(&self.manual_host, port, Some(&self.manual_label)) {
                                Ok(dev) => {
                                    self.manual_error = None;
                                    self.connect_device(dev);
                                }
                                Err(err) => self.manual_error = Some(err),
                            }
                        }
                        Err(_) => {
                            self.manual_error =
                                Some("Port must be a valid number (1-65535).".into())
                        }
                    }
                }
            });
            if let Some(hint) = vpn_hint_for_host(&self.manual_host) {
                ui.colored_label(Color32::from_rgb(255, 159, 10), RichText::new(hint).small());
            }
            if let Some(ref probe_msg) = self.last_probe_status {
                ui.label(RichText::new(probe_msg).small());
            }
            if let Some(ref err) = self.manual_error {
                ui.colored_label(Color32::from_rgb(255, 99, 90), err);
            }
        });
    }

    fn render_audio_tab(&mut self, ui: &mut egui::Ui, conn_state: &ConnectionState) {
        let t = self.config.language.strings();
        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.audio_output_mode).strong());
            ui.add_space(4.0);
            for mode in [AudioMode::StreamOnly, AudioMode::LocalAndStream] {
                if ui
                    .radio_value(&mut self.config.audio_mode, mode, mode.label())
                    .changed()
                {
                    let _ = self.config.save();
                }
            }
            ui.label(
                RichText::new(
                    "In 'Stream only' mode, your PC speakers are muted during streaming and cleanly restored on disconnect or exit.",
                )
                .small()
                .weak(),
            );
            ui.add_space(6.0);
            let mut cap_pct = (self.config.max_volume_cap * 100.0).round();
            let cap_resp = ui.add(
                egui::Slider::new(&mut cap_pct, 10.0..=100.0)
                    .suffix("%")
                    .text("Safe Max Volume Cap"),
            );
            if cap_resp.changed() {
                self.config.set_max_volume_cap(cap_pct / 100.0);
                self.pipeline
                    .set_volume(self.config.volume, self.config.muted);
            }
            if cap_resp.drag_stopped() || (cap_resp.changed() && !cap_resp.dragged()) {
                let _ = self.config.save();
            }
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.latency_presets).strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for preset in [
                    LatencyPreset::Gaming,
                    LatencyPreset::Video,
                    LatencyPreset::Music,
                ] {
                    if ui
                        .selectable_label(self.config.latency_preset == preset, preset.label())
                        .clicked()
                    {
                        self.config.apply_preset(preset);
                        self.pipeline.set_latency_ms(self.config.latency_ms);
                        let _ = self.config.save();
                    }
                }
            });
            ui.add_space(6.0);
            let mut ms = self.config.latency_ms;
            let latency_resp = ui.add(
                egui::Slider::new(&mut ms, MIN_LATENCY_MS..=MAX_LATENCY_MS)
                    .suffix(" ms")
                    .text(t.buffer_latency),
            );
            if latency_resp.changed() {
                self.config.set_custom_latency_ms(ms);
                self.pipeline.set_latency_ms(self.config.latency_ms);
            }
            if latency_resp.drag_stopped() || (latency_resp.changed() && !latency_resp.dragged()) {
                let _ = self.config.save();
            }
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.encoding_rate).strong());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for codec in [CodecPreference::Alac, CodecPreference::PcmL16] {
                    if ui
                        .radio_value(&mut self.config.codec, codec, codec.label())
                        .changed()
                    {
                        let _ = self.config.save();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(t.target_sample_rate);
                for sr in [44_100u32, 48_000u32] {
                    if ui
                        .radio_value(
                            &mut self.config.target_sample_rate,
                            sr,
                            format!("{:.1} kHz", sr as f32 / 1000.0),
                        )
                        .changed()
                    {
                        let _ = self.config.save();
                    }
                }
            });
            if conn_state.is_active() {
                ui.label(
                    RichText::new("Reconnect to apply codec or sample rate changes.")
                        .small()
                        .weak(),
                );
            }
            ui.add_space(6.0);
            if ui.button("Reset Audio Defaults").clicked() {
                self.config.reset_audio_defaults();
                self.eq_enabled = false;
                self.eq_gains_db = [0.0; crate::audio::dsp::EQ_BAND_COUNT];
                self.balance = 0.0;
                self.night_mode_drc = false;
                self.widener_enabled = false;
                self.widener_width = 1.0;
                self.voice_ducking_enabled = false;
                self.auto_jitter = true;
                self.sleep_timer_minutes = None;
                self.pipeline.set_sleep_timer_minutes(None);
                self.pipeline
                    .set_volume(self.config.volume, self.config.muted);
                self.pipeline.set_latency_ms(self.config.latency_ms);
                self.pipeline.set_auto_jitter(self.auto_jitter);
                self.pipeline.set_eq(self.eq_enabled, self.eq_gains_db);
                self.pipeline.set_balance(self.balance);
                self.pipeline.set_night_mode(self.night_mode_drc);
                self.pipeline
                    .set_stereo_widener(self.widener_enabled, self.widener_width);
                self.pipeline
                    .set_voice_ducking(self.voice_ducking_enabled, false);
                let _ = self.config.save();
                self.status_toast = Some("Audio & DSP settings reset to defaults.".into());
            }
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            egui::CollapsingHeader::new(RichText::new("Advanced DSP & Smart Audio").strong())
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Quick Profiles:").small().weak());
                        for profile in AudioProfile::presets() {
                            if ui.small_button(&profile.name).clicked() {
                                self.apply_audio_profile(profile);
                            }
                        }
                    });
                    ui.separator();
                    if ui
                        .checkbox(&mut self.auto_jitter, "Auto Adaptive Wi-Fi Jitter Buffer")
                        .changed()
                    {
                        self.pipeline.set_auto_jitter(self.auto_jitter);
                    }
                    if ui
                        .checkbox(&mut self.night_mode_drc, "Night Mode DRC (Limiter)")
                        .changed()
                    {
                        self.pipeline.set_night_mode(self.night_mode_drc);
                    }
                    if ui
                        .checkbox(
                            &mut self.voice_ducking_enabled,
                            "Smart Voice Ducking (Zoom / Teams / Discord)",
                        )
                        .changed()
                    {
                        self.pipeline
                            .set_voice_ducking(self.voice_ducking_enabled, false);
                    }
                    if ui
                        .checkbox(&mut self.widener_enabled, "Stereo Widening (Mid/Side)")
                        .changed()
                    {
                        self.pipeline
                            .set_stereo_widener(self.widener_enabled, self.widener_width);
                    }
                    if self.widener_enabled
                        && ui
                            .add(
                                egui::Slider::new(&mut self.widener_width, 0.0..=2.0).text("Width"),
                            )
                            .changed()
                    {
                        self.pipeline
                            .set_stereo_widener(self.widener_enabled, self.widener_width);
                    }
                    ui.separator();
                    if ui
                        .add(
                            egui::Slider::new(&mut self.balance, -1.0..=1.0)
                                .text("L/R Channel Balance"),
                        )
                        .changed()
                    {
                        self.pipeline.set_balance(self.balance);
                    }
                    if ui
                        .checkbox(&mut self.eq_enabled, "5-Band Biquad EQ")
                        .changed()
                    {
                        self.pipeline.set_eq(self.eq_enabled, self.eq_gains_db);
                    }
                    if self.eq_enabled {
                        let freqs = crate::audio::dsp::EQ_BAND_FREQUENCIES_HZ;
                        let mut changed = false;
                        for (i, &freq) in freqs.iter().enumerate() {
                            let label = if freq >= 1000.0 {
                                format!("{:.1} kHz", freq / 1000.0)
                            } else {
                                format!("{freq:.0} Hz")
                            };
                            if ui
                                .add(
                                    egui::Slider::new(&mut self.eq_gains_db[i], -12.0..=12.0)
                                        .suffix(" dB")
                                        .text(label),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        }
                        if changed {
                            self.pipeline.set_eq(self.eq_enabled, self.eq_gains_db);
                        }
                    }
                });
        });
    }

    fn render_windows_tab(&mut self, ui: &mut egui::Ui) {
        let t = self.config.language.strings();
        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.windows_behavior).strong());
            ui.add_space(4.0);

            if ui
                .checkbox(&mut self.config.start_with_windows, t.start_with_windows)
                .changed()
            {
                match autostart::set_start_with_windows(self.config.start_with_windows) {
                    Ok(()) => {
                        let _ = self.config.save();
                        self.status_toast = Some("Startup setting updated.".into());
                    }
                    Err(err) => {
                        self.config.start_with_windows = !self.config.start_with_windows;
                        self.status_toast = Some(err);
                    }
                }
            }

            if ui
                .checkbox(&mut self.config.minimize_to_tray, t.minimize_to_tray)
                .changed()
            {
                let _ = self.config.save();
            }

            if ui
                .checkbox(
                    &mut self.config.auto_connect_on_launch,
                    "Auto-connect to last speaker on launch",
                )
                .changed()
            {
                let _ = self.config.save();
            }

            if ui
                .checkbox(&mut self.config.auto_reconnect, t.auto_reconnect)
                .changed()
            {
                let _ = self.config.save();
            }

            ui.add_space(4.0);
            let hk_text = self
                .hotkey
                .as_ref()
                .map(|h| format!("Global Mute Hotkey: {} (active)", h.description()))
                .unwrap_or_else(|| "Global Mute Hotkey: unavailable (conflict)".into());
            ui.label(RichText::new(hk_text).small().weak());
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.firewall_title).strong());
            ui.add_space(4.0);
            ui.label(
                "mDNS discovery (UDP 5353) and RAOP control/retransmit packets require inbound UDP \
                 on your Private home Wi-Fi profile. You can configure or remove the scoped rule below:",
            );
            ui.add_space(6.0);
            let status_txt = if self.firewall_installed {
                "Rule status: Installed (Private profile, UDP only)"
            } else {
                "Rule status: Not installed"
            };
            ui.label(RichText::new(status_txt).small());
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if ui.button(t.setup_firewall).clicked() {
                    match firewall::install_private_firewall_rule_uac() {
                        Ok(()) => {
                            self.firewall_installed = true;
                            self.status_toast = Some("Firewall rule requested via UAC.".into());
                        }
                        Err(err) => self.status_toast = Some(err),
                    }
                }
                if ui.button(t.remove_firewall).clicked() {
                    match firewall::remove_private_firewall_rule_uac() {
                        Ok(()) => {
                            self.firewall_installed = false;
                            self.status_toast =
                                Some("Firewall rule cleanup requested via UAC.".into());
                        }
                        Err(err) => self.status_toast = Some(err),
                    }
                }
                if ui.button(t.refresh_status).clicked() {
                    self.firewall_installed = firewall::check_rule_exists();
                }
            });
        });
    }

    fn render_diagnostics_tab(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        stats: &crate::pipeline::PipelineStats,
    ) {
        let t = self.config.language.strings();
        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t.updates_title).strong());
                    ui.label(
                        RichText::new(format!(
                            "Current version: v{} • Actively maintained — v2 is coming soon!",
                            env!("CARGO_PKG_VERSION")
                        ))
                        .small()
                        .weak(),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t.check_updates).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(
                            "https://github.com/ishanp8761/homepod-for-windows/releases/latest",
                        ));
                        self.status_toast =
                            Some("Opened releases page to check for updates.".into());
                    }
                });
            });
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.label(RichText::new(t.live_stats).strong());
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Health: {}/100", stats.health_score));
                ui.separator();
                ui.label(format!("Packets sent: {}", stats.packets_sent));
                ui.separator();
                ui.label(format!("Ring buffer: {} ms", stats.buffer_fill_ms));
                ui.separator();
                ui.label(format!("Overruns: {}", stats.overruns));
                ui.separator();
                ui.label(format!("Underruns: {}", stats.underruns));
                ui.separator();
                ui.label(format!(
                    "PC audio muted: {}",
                    if stats.local_muted { "Yes" } else { "No" }
                ));
            });
            ui.add_space(6.0);
            egui::CollapsingHeader::new("Stream Details (v2 Diagnostics)")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(format!("Codec: {}", self.config.codec.label()));
                    ui.label("Encryption: Plain RAOP (AirPlay 1)");
                    ui.label(format!("Network jitter: {} ms", stats.jitter_ms));
                    ui.label(format!("RTP retransmits: {}", stats.retransmits));
                    ui.label(format!(
                        "DSP idle bypass: {}",
                        if stats.dsp_bypassed {
                            "Active"
                        } else {
                            "Processing"
                        }
                    ));
                    ui.label(format!(
                        "Safe volume cap: {}%",
                        (self.config.max_volume_cap * 100.0).round() as u32
                    ));
                });
        });
        ui.add_space(10.0);

        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(t.recent_events).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Copy Support Report").clicked() {
                        let report = logging::format_diagnostic_report(&DiagnosticSummary {
                            app_version: env!("CARGO_PKG_VERSION"),
                            codec: self.config.codec.label(),
                            sample_rate: self.config.target_sample_rate,
                            latency_ms: self.config.latency_ms,
                            health_score: stats.health_score,
                            jitter_ms: stats.jitter_ms,
                            retransmits: stats.retransmits,
                            overruns: stats.overruns,
                            underruns: stats.underruns,
                            packets_sent: stats.packets_sent,
                        });
                        ui.output_mut(|o| o.copied_text = report);
                        self.status_toast = Some("Copied redacted markdown support report.".into());
                    }
                    if ui.button(t.copy_redacted_logs).clicked() {
                        let redacted = logging::export_redacted_logs();
                        ui.output_mut(|o| o.copied_text = redacted);
                        self.status_toast =
                            Some("Copied logs with IPs & device IDs redacted.".into());
                    }
                    if ui.button("Clear Logs").clicked() {
                        logging::clear_logs();
                        self.status_toast = Some("Event log cleared.".into());
                    }
                });
            });
            ui.add_space(6.0);
            let lines = logging::recent_lines();
            egui::ScrollArea::vertical()
                .max_height(240.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for line in lines {
                        ui.label(RichText::new(line).monospace().small());
                    }
                });
        });
    }
}
