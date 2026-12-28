//! Per-application audio routing using Windows WASAPI Process Loopback.
//!
//! Uses `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK` (Windows 10 build 20348+ / Windows 11)
//! when targeting a specific application PID, with automatic fallback to full system
//! loopback capture on older OS versions or non-Windows platforms.

/// Minimum Windows 10/11 build number supporting `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`.
pub const MIN_WINDOWS_PROCESS_LOOPBACK_BUILD: u32 = 20_348;

/// Metadata for an active audio-producing application shown in the UI/tray menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioProcessInfo {
    pub pid: u32,
    pub name: String,
    pub window_title: Option<String>,
    pub has_icon: bool,
}

/// Selected audio capture target for the streaming pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CaptureTarget {
    /// Capture all system render output (default fallback).
    #[default]
    FullSystemLoopback,
    /// Capture audio exclusively from the specified process ID.
    ProcessLoopback { pid: u32, app_name: String },
}

impl CaptureTarget {
    pub fn label(&self) -> String {
        match self {
            Self::FullSystemLoopback => "All System Audio".to_string(),
            Self::ProcessLoopback { pid, app_name } => format!("{app_name} (PID {pid})"),
        }
    }

    pub fn is_per_app(&self) -> bool {
        matches!(self, Self::ProcessLoopback { .. })
    }
}

/// Returns whether a given Windows build number supports per-process loopback capture.
pub fn supports_process_loopback_build(windows_build: u32) -> bool {
    windows_build >= MIN_WINDOWS_PROCESS_LOOPBACK_BUILD
}

/// Resolves the effective capture target, falling back to full system loopback if
/// per-process loopback is unavailable on the current platform or OS build.
pub fn resolve_capture_target(requested: CaptureTarget, windows_build: Option<u32>) -> CaptureTarget {
    match (requested, windows_build) {
        (CaptureTarget::ProcessLoopback { pid, app_name }, Some(build))
            if supports_process_loopback_build(build) && pid > 0 =>
        {
            CaptureTarget::ProcessLoopback { pid, app_name }
        }
        _ => CaptureTarget::FullSystemLoopback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_only_windows_build_20348_and_newer() {
        assert!(!supports_process_loopback_build(19_045));
        assert!(supports_process_loopback_build(20_348));
        assert!(supports_process_loopback_build(22_631));
    }

    #[test]
    fn falls_back_to_full_loopback_when_unsupported() {
        let req = CaptureTarget::ProcessLoopback {
            pid: 4242,
            app_name: "Spotify".into(),
        };
        assert_eq!(
            resolve_capture_target(req.clone(), Some(19_045)),
            CaptureTarget::FullSystemLoopback
        );
        assert_eq!(
            resolve_capture_target(req.clone(), None),
            CaptureTarget::FullSystemLoopback
        );
        assert_eq!(resolve_capture_target(req.clone(), Some(22_631)), req);
    }
}
