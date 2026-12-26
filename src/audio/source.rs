//! Audio capture source selection for system-wide and per-app loopback.

use serde::{Deserialize, Serialize};

/// Determines whether loopback captures all system output or a single process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AudioSourceMode {
    #[default]
    AllSystemAudio,
    SpecificApplication {
        pid: u32,
        process_name: String,
    },
}

impl AudioSourceMode {
    pub fn label(&self) -> String {
        match self {
            Self::AllSystemAudio => "All System Audio".into(),
            Self::SpecificApplication { pid, process_name } => {
                format!("{process_name} (PID {pid})")
            }
        }
    }
}

/// Returns whether per-process loopback capture is supported on the current OS.
pub fn supports_process_loopback() -> bool {
    cfg!(any(target_os = "windows", target_os = "linux"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_audio_source_labels() {
        assert_eq!(AudioSourceMode::AllSystemAudio.label(), "All System Audio");
        let app = AudioSourceMode::SpecificApplication {
            pid: 4242,
            process_name: "spotify.exe".into(),
        };
        assert_eq!(app.label(), "spotify.exe (PID 4242)");
    }
}
// Note: Per-process loopback requires Windows 10 2004+ or PipeWire on Linux.
