//! Cross-platform system power, network, and audio-device change events.
//!
//! Used by the streaming pipeline to pause cleanly on sleep/wake, network
//! interface transitions, or default output device changes and auto-reconnect.

/// Windows `WM_POWERBROADCAST` message and wParam constants for sleep/wake hooks.
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const PBT_APMSUSPEND: usize = 0x0004;
pub const PBT_APMRESUMESUSPEND: usize = 0x0007;
pub const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

/// Maps a Windows `WM_POWERBROADCAST` `wparam` value to a `SystemEvent`.
pub fn from_windows_power_broadcast(wparam: usize) -> Option<SystemEvent> {
    match wparam {
        PBT_APMSUSPEND => Some(SystemEvent::Suspend),
        PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => Some(SystemEvent::Resume),
        _ => None,
    }
}

/// System-level lifecycle event relevant to an active streaming session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemEvent {
    Suspend,
    Resume,
    NetworkChanged,
    DefaultAudioDeviceChanged,
}

impl SystemEvent {
    pub fn should_reconnect(self) -> bool {
        matches!(
            self,
            Self::Resume | Self::NetworkChanged | Self::DefaultAudioDeviceChanged
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Suspend => "System suspending",
            Self::Resume => "System resumed from sleep",
            Self::NetworkChanged => "Network interface changed",
            Self::DefaultAudioDeviceChanged => "Default audio device changed",
        }
    }
}

/// Exponential backoff policy for silent reconnect after sleep/wake or network drops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectPolicy {
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub max_attempts: u32,
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self {
            initial_delay_ms: 1_000,
            max_delay_ms: 16_000,
            max_attempts: 8,
        }
    }
}

impl ReconnectPolicy {
    pub fn delay_ms_for_attempt(self, attempt: u32) -> u64 {
        let shift = attempt.min(10);
        let scaled = self.initial_delay_ms.saturating_mul(1u64 << shift);
        scaled.min(self.max_delay_ms)
    }

    pub fn should_retry(self, attempt: u32) -> bool {
        attempt < self.max_attempts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnect_flag_matches_event_semantics() {
        assert!(!SystemEvent::Suspend.should_reconnect());
        assert!(SystemEvent::Resume.should_reconnect());
        assert!(SystemEvent::NetworkChanged.should_reconnect());
        assert!(SystemEvent::DefaultAudioDeviceChanged.should_reconnect());
    }

    #[test]
    fn reconnect_backoff_doubles_and_caps() {
        let policy = ReconnectPolicy::default();
        assert_eq!(policy.delay_ms_for_attempt(0), 1_000);
        assert_eq!(policy.delay_ms_for_attempt(1), 2_000);
        assert_eq!(policy.delay_ms_for_attempt(4), 16_000);
        assert_eq!(policy.delay_ms_for_attempt(99), 16_000);
        assert!(policy.should_retry(0));
        assert!(!policy.should_retry(policy.max_attempts));
    }
}
// Intended to bridge Windows WM_POWERBROADCAST and Linux D-Bus sleep signals.
