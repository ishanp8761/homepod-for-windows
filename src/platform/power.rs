//! Cross-platform system power, network, and audio-device change events.
//!
//! Used by the streaming pipeline to pause cleanly on sleep/wake, network
//! interface transitions, or default output device changes and auto-reconnect.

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
}
// Intended to bridge Windows WM_POWERBROADCAST and Linux D-Bus sleep signals.
