//! Linux platform integration helpers (`x86_64-unknown-linux-gnu`).
//!
//! Documents and encapsulates PipeWire / PulseAudio loopback detection,
//! MPRIS D-Bus metadata integration points, and XDG configuration paths.

use std::path::PathBuf;

/// Returns the preferred XDG config directory (`~/.config/HomePodForWindows`).
pub fn linux_config_dir() -> Option<PathBuf> {
    directories::ProjectDirs::from("io", "homepodforwindows", "HomePodForWindows")
        .map(|p| p.config_dir().to_path_buf())
}

/// Identifies the available Linux audio backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxAudioBackend {
    PipeWire,
    PulseAudio,
    Unknown,
}

impl LinuxAudioBackend {
    pub fn detect() -> Self {
        if std::env::var_os("PIPEWIRE_RUNTIME_DIR").is_some() {
            Self::PipeWire
        } else if std::env::var_os("PULSE_SERVER").is_some() {
            Self::PulseAudio
        } else {
            Self::Unknown
        }
    }
}
// Prefers PipeWire when available and falls back to PulseAudio.
