use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const MIN_LATENCY_MS: u32 = 100;
pub const MAX_LATENCY_MS: u32 = 3000;
const DEFAULT_HOTKEY: &str = "Ctrl+Shift+H";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("could not resolve application configuration directory")]
    NoConfigDir,
    #[error("I/O error accessing configuration: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse configuration TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("failed to serialize configuration TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioMode {
    #[default]
    StreamOnly,
    LocalAndStream,
}

impl AudioMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::StreamOnly => "Stream only (mute PC speakers)",
            Self::LocalAndStream => "Local + Stream",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LatencyPreset {
    Gaming,
    Video,
    #[default]
    Music,
    Custom,
}

impl LatencyPreset {
    pub fn default_ms(self) -> u32 {
        match self {
            Self::Gaming => 150,
            Self::Video => 350,
            Self::Music => 1000,
            Self::Custom => 500,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Gaming => "Gaming (150 ms)",
            Self::Video => "Video (350 ms)",
            Self::Music => "Music (1000 ms)",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CodecPreference {
    #[default]
    Alac,
    PcmL16,
}

impl CodecPreference {
    pub fn label(self) -> &'static str {
        match self {
            Self::Alac => "ALAC (Lossless, recommended)",
            Self::PcmL16 => "Uncompressed PCM (L16)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProtocolMode {
    /// Try AirPlay 2 first and automatically fall back to AirPlay 1 (RAOP).
    #[default]
    Auto,
    /// Force AirPlay 2 (HAP / HTTP) without falling back to RAOP.
    ForceAirPlay2,
    /// Force legacy AirPlay 1 (RAOP).
    ForceAirPlay1,
}

impl ProtocolMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto (AirPlay 2 → AirPlay 1 fallback)",
            Self::ForceAirPlay2 => "Force AirPlay 2",
            Self::ForceAirPlay1 => "Force AirPlay 1 (RAOP)",
        }
    }
}

use crate::audio::volume_guard::{clamp_volume_to_cap, sanitize_volume_cap, MAX_SAFE_VOLUME_CAP};

fn default_max_volume_cap() -> f32 {
    MAX_SAFE_VOLUME_CAP
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedDevice {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub model: String,
    pub device_id: Option<String>,
    #[serde(default)]
    pub latency_offset_ms: i32,
    #[serde(default)]
    pub preferred_volume: Option<f32>,
    #[serde(default)]
    pub protocol_mode: ProtocolMode,
    #[serde(default)]
    pub last_working_protocol: Option<ProtocolMode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub last_device: Option<SavedDevice>,
    pub remembered_devices: Vec<SavedDevice>,
    pub auto_connect_on_launch: bool,
    pub auto_reconnect: bool,
    pub audio_mode: AudioMode,
    pub latency_preset: LatencyPreset,
    pub latency_ms: u32,
    pub volume: f32,
    #[serde(default = "default_max_volume_cap")]
    pub max_volume_cap: f32,
    pub muted: bool,
    pub codec: CodecPreference,
    pub target_sample_rate: u32,
    pub theme: ThemeMode,
    pub language: Language,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub global_hotkey: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            last_device: None,
            remembered_devices: Vec::new(),
            auto_connect_on_launch: false,
            auto_reconnect: true,
            audio_mode: AudioMode::StreamOnly,
            latency_preset: LatencyPreset::Music,
            latency_ms: LatencyPreset::Music.default_ms(),
            volume: 0.75,
            max_volume_cap: MAX_SAFE_VOLUME_CAP,
            muted: false,
            codec: CodecPreference::Alac,
            target_sample_rate: 44_100,
            theme: ThemeMode::System,
            language: Language::En,
            start_with_windows: false,
            minimize_to_tray: true,
            global_hotkey: DEFAULT_HOTKEY.to_string(),
        }
    }
}

const MAX_REMEMBERED_DEVICES: usize = 64;
const MIN_DEVICE_LATENCY_OFFSET_MS: i32 = -500;
const MAX_DEVICE_LATENCY_OFFSET_MS: i32 = 500;

fn sanitize_saved_device(dev: &mut SavedDevice) -> bool {
    dev.host = dev.host.trim().to_string();
    dev.name = dev.name.trim().to_string();
    if dev.host.is_empty()
        || dev.port == 0
        || dev.host.len() > 255
        || dev.host.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\' | '?' | '#' | '@')
        })
    {
        return false;
    }
    if dev.name.is_empty() {
        dev.name = dev.host.clone();
    }
    dev.latency_offset_ms = dev
        .latency_offset_ms
        .clamp(MIN_DEVICE_LATENCY_OFFSET_MS, MAX_DEVICE_LATENCY_OFFSET_MS);
    dev.preferred_volume = dev
        .preferred_volume
        .filter(|v| v.is_finite())
        .map(|v| v.clamp(0.0, 1.0));
    true
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        self.latency_ms = self.latency_ms.clamp(MIN_LATENCY_MS, MAX_LATENCY_MS);
        self.max_volume_cap = sanitize_volume_cap(self.max_volume_cap);
        if !self.volume.is_finite() {
            self.volume = 0.75;
        }
        self.volume = clamp_volume_to_cap(self.volume, self.max_volume_cap);
        if self.target_sample_rate != 44_100 && self.target_sample_rate != 48_000 {
            self.target_sample_rate = 44_100;
        }
        if self.global_hotkey.trim().is_empty() {
            self.global_hotkey = DEFAULT_HOTKEY.to_string();
        }
        if let Some(ref mut dev) = self.last_device {
            if !sanitize_saved_device(dev) {
                self.last_device = None;
            }
        }
        let mut deduped =
            Vec::with_capacity(self.remembered_devices.len().min(MAX_REMEMBERED_DEVICES));
        for mut dev in self.remembered_devices.drain(..) {
            if !sanitize_saved_device(&mut dev) {
                continue;
            }
            if let Some(existing) = deduped
                .iter_mut()
                .find(|d: &&mut SavedDevice| d.host == dev.host && d.port == dev.port)
            {
                *existing = dev;
            } else if deduped.len() < MAX_REMEMBERED_DEVICES {
                deduped.push(dev);
            }
        }
        self.remembered_devices = deduped;
    }

    pub fn apply_preset(&mut self, preset: LatencyPreset) {
        self.latency_preset = preset;
        if preset != LatencyPreset::Custom {
            self.latency_ms = preset.default_ms();
        }
    }

    pub fn set_custom_latency_ms(&mut self, ms: u32) {
        self.latency_ms = ms.clamp(MIN_LATENCY_MS, MAX_LATENCY_MS);
        self.latency_preset = match self.latency_ms {
            150 => LatencyPreset::Gaming,
            350 => LatencyPreset::Video,
            1000 => LatencyPreset::Music,
            _ => LatencyPreset::Custom,
        };
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = clamp_volume_to_cap(volume, self.max_volume_cap);
    }

    pub fn set_max_volume_cap(&mut self, cap: f32) {
        self.max_volume_cap = sanitize_volume_cap(cap);
        self.volume = clamp_volume_to_cap(self.volume, self.max_volume_cap);
    }

    pub fn nudge_volume(&mut self, delta: f32) {
        let next = if self.volume.is_finite() {
            self.volume + delta
        } else {
            0.75
        };
        self.volume = clamp_volume_to_cap(next, self.max_volume_cap);
    }

    pub fn reset_audio_defaults(&mut self) {
        let defaults = Self::default();
        self.audio_mode = defaults.audio_mode;
        self.latency_preset = defaults.latency_preset;
        self.latency_ms = defaults.latency_ms;
        self.codec = defaults.codec;
        self.target_sample_rate = defaults.target_sample_rate;
        self.max_volume_cap = defaults.max_volume_cap;
        self.volume = defaults.volume;
        self.muted = defaults.muted;
    }

    pub fn remembered_device(&self, host: &str, port: u16) -> Option<&SavedDevice> {
        self.remembered_devices
            .iter()
            .find(|d| d.host == host && d.port == port)
    }

    pub fn update_remembered_volume(&mut self, host: &str, port: u16, volume: f32) {
        let clamped = clamp_volume_to_cap(volume, self.max_volume_cap);
        if let Some(dev) = self
            .remembered_devices
            .iter_mut()
            .find(|d| d.host == host && d.port == port)
        {
            dev.preferred_volume = Some(clamped);
        }
        if let Some(ref mut last) = self.last_device {
            if last.host == host && last.port == port {
                last.preferred_volume = Some(clamped);
            }
        }
    }

    pub fn remember_device(&mut self, mut dev: SavedDevice) {
        if !sanitize_saved_device(&mut dev) {
            return;
        }
        if let Some(existing) = self
            .remembered_devices
            .iter_mut()
            .find(|d| d.host == dev.host && d.port == dev.port)
        {
            *existing = dev;
        } else {
            if self.remembered_devices.len() >= MAX_REMEMBERED_DEVICES {
                self.remembered_devices.remove(0);
            }
            self.remembered_devices.push(dev);
        }
    }

    pub fn remove_remembered_device(&mut self, host: &str, port: u16) {
        self.remembered_devices
            .retain(|d| !(d.host == host && d.port == port));
    }

    pub fn raop_volume_db(&self) -> f32 {
        linear_volume_to_raop_db(
            clamp_volume_to_cap(self.volume, self.max_volume_cap),
            self.muted,
        )
    }

    pub fn config_path() -> Result<PathBuf, ConfigError> {
        let proj = directories::ProjectDirs::from("io", "homepodforwindows", "HomePodForWindows")
            .ok_or(ConfigError::NoConfigDir)?;
        Ok(proj.config_dir().join("config.toml"))
    }

    pub fn load_from_path(path: &Path) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        let mut cfg: Self = toml::from_str(&raw)?;
        cfg.sanitize();
        Ok(cfg)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut sanitized = self.clone();
        sanitized.sanitize();
        let serialized = toml::to_string_pretty(&sanitized)?;
        static TMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = TMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("config.toml");
        let tmp_name = format!(".{file_name}.tmp.{}.{seq}", std::process::id());
        let tmp_path = match path.parent() {
            Some(parent) => parent.join(tmp_name),
            None => PathBuf::from(tmp_name),
        };
        if let Err(err) = fs::write(&tmp_path, serialized) {
            let _ = fs::remove_file(&tmp_path);
            return Err(ConfigError::Io(err));
        }
        if let Err(err) = fs::rename(&tmp_path, path) {
            // On Windows, rename can fail if target exists; fall back safely.
            let _ = fs::remove_file(path);
            if let Err(rename_err) = fs::rename(&tmp_path, path) {
                let _ = fs::remove_file(&tmp_path);
                return Err(ConfigError::Io(if rename_err.raw_os_error().is_some() {
                    rename_err
                } else {
                    err
                }));
            }
        }
        Ok(())
    }

    pub fn load() -> Self {
        match Self::config_path().and_then(|p| Self::load_from_path(&p)) {
            Ok(cfg) => cfg,
            Err(err) => {
                tracing::warn!("Failed to load config, using defaults: {err}");
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::config_path()?;
        self.save_to_path(&path)
    }
}

pub fn linear_volume_to_raop_db(volume: f32, muted: bool) -> f32 {
    if muted || !volume.is_finite() || volume <= 0.0001 {
        return -144.0;
    }
    let clamped = volume.clamp(0.0, 1.0);
    -30.0 + (clamped * 30.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_out_of_range_values() {
        let mut cfg = AppConfig {
            latency_ms: 99_999,
            volume: f32::NAN,
            target_sample_rate: 12_345,
            global_hotkey: "   ".into(),
            ..AppConfig::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.latency_ms, MAX_LATENCY_MS);
        assert!((cfg.volume - 0.75).abs() < f32::EPSILON);
        assert_eq!(cfg.target_sample_rate, 44_100);
        assert_eq!(cfg.global_hotkey, DEFAULT_HOTKEY);
    }

    #[test]
    fn raop_volume_mapping_is_bounded() {
        assert_eq!(linear_volume_to_raop_db(0.5, true), -144.0);
        assert_eq!(linear_volume_to_raop_db(0.0, false), -144.0);
        assert!((linear_volume_to_raop_db(1.0, false) - 0.0).abs() < 1e-5);
        assert!((linear_volume_to_raop_db(0.5, false) - (-15.0)).abs() < 1e-5);
    }

    #[test]
    fn roundtrip_config_file() {
        let dir = std::env::temp_dir().join(format!("hpfw_cfg_test_{}", std::process::id()));
        let path = dir.join("config.toml");
        let mut cfg = AppConfig::default();
        cfg.set_custom_latency_ms(420);
        cfg.audio_mode = AudioMode::LocalAndStream;
        cfg.last_device = Some(SavedDevice {
            name: "Living Room".into(),
            host: "192.168.1.42".into(),
            port: 7000,
            model: "AudioAccessory5,1".into(),
            device_id: Some("AA:BB:CC:DD:EE:FF".into()),
            latency_offset_ms: 0,
            preferred_volume: Some(0.6),
            protocol_mode: ProtocolMode::Auto,
            last_working_protocol: None,
        });
        cfg.save_to_path(&path).expect("save config");
        let loaded = AppConfig::load_from_path(&path).expect("load config");
        assert_eq!(loaded.latency_ms, 420);
        assert_eq!(loaded.latency_preset, LatencyPreset::Custom);
        assert_eq!(loaded.audio_mode, AudioMode::LocalAndStream);
        assert_eq!(loaded.last_device, cfg.last_device);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nudge_volume_and_reset_audio_defaults_behave_safely() {
        let mut cfg = AppConfig::default();
        cfg.nudge_volume(0.5);
        assert!((cfg.volume - 1.0).abs() < 1e-5);
        cfg.nudge_volume(-2.0);
        assert!((cfg.volume - 0.0).abs() < 1e-5);

        cfg.latency_ms = 250;
        cfg.codec = CodecPreference::PcmL16;
        cfg.target_sample_rate = 48_000;
        cfg.set_max_volume_cap(0.6);
        cfg.reset_audio_defaults();
        assert_eq!(cfg.latency_ms, LatencyPreset::Music.default_ms());
        assert_eq!(cfg.codec, CodecPreference::Alac);
        assert_eq!(cfg.target_sample_rate, 44_100);
        assert!((cfg.max_volume_cap - 1.0).abs() < 1e-5);
    }

    #[test]
    fn video_preset_targets_low_latency_sync() {
        let mut cfg = AppConfig::default();
        cfg.apply_preset(LatencyPreset::Video);
        assert_eq!(cfg.latency_ms, 350);
    }

    #[test]
    fn remember_and_remove_devices_deduplicates() {
        let mut cfg = AppConfig::default();
        let dev = SavedDevice {
            name: "Office".into(),
            host: "192.168.1.88".into(),
            port: 5000,
            model: "ShairportSync".into(),
            device_id: None,
            latency_offset_ms: 25,
            preferred_volume: Some(0.55),
            protocol_mode: ProtocolMode::Auto,
            last_working_protocol: None,
        };
        cfg.remember_device(dev.clone());
        cfg.remember_device(dev);
        assert_eq!(cfg.remembered_devices.len(), 1);
        cfg.update_remembered_volume("192.168.1.88", 5000, 0.4);
        assert_eq!(
            cfg.remembered_device("192.168.1.88", 5000)
                .and_then(|d| d.preferred_volume),
            Some(0.4)
        );
        cfg.remove_remembered_device("192.168.1.88", 5000);
        assert!(cfg.remembered_devices.is_empty());
    }

    #[test]
    fn max_volume_cap_clamps_volume_and_raop_db() {
        let mut cfg = AppConfig::default();
        cfg.set_max_volume_cap(0.5);
        cfg.set_volume(0.95);
        assert!((cfg.volume - 0.5).abs() < 1e-5);
        cfg.nudge_volume(0.3);
        assert!((cfg.volume - 0.5).abs() < 1e-5);
        assert!((cfg.raop_volume_db() - (-15.0)).abs() < 1e-4);
    }

    #[test]
    fn sanitize_prunes_invalid_devices_and_clamps_offsets() {
        let mut cfg = AppConfig {
            last_device: Some(SavedDevice {
                name: "Bad".into(),
                host: "192.168.1.5/evil".into(),
                port: 5000,
                model: "Test".into(),
                device_id: None,
                latency_offset_ms: 9999,
                preferred_volume: Some(2.0),
                protocol_mode: ProtocolMode::Auto,
                last_working_protocol: None,
            }),
            remembered_devices: vec![
                SavedDevice {
                    name: "   ".into(),
                    host: "192.168.1.20".into(),
                    port: 5000,
                    model: "Shairport".into(),
                    device_id: None,
                    latency_offset_ms: 9999,
                    preferred_volume: Some(f32::NAN),
                    protocol_mode: ProtocolMode::Auto,
                    last_working_protocol: None,
                },
                SavedDevice {
                    name: "ZeroPort".into(),
                    host: "192.168.1.21".into(),
                    port: 0,
                    model: "Shairport".into(),
                    device_id: None,
                    latency_offset_ms: 0,
                    preferred_volume: None,
                    protocol_mode: ProtocolMode::Auto,
                    last_working_protocol: None,
                },
            ],
            ..AppConfig::default()
        };
        cfg.sanitize();
        assert!(cfg.last_device.is_none());
        assert_eq!(cfg.remembered_devices.len(), 1);
        assert_eq!(cfg.remembered_devices[0].name, "192.168.1.20");
        assert_eq!(
            cfg.remembered_devices[0].latency_offset_ms,
            MAX_DEVICE_LATENCY_OFFSET_MS
        );
        assert_eq!(cfg.remembered_devices[0].preferred_volume, None);
    }
}
