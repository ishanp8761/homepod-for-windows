//! Dual AirPlay 2 + AirPlay 1 (RAOP) protocol coordinator with automatic fallback.
//!
//! Keeps all existing AirPlay 1 (RAOP) paths intact while adding AirPlay 2 session
//! negotiation, pairing state tracking, and seamless automatic fallback when a
//! target device only supports AirPlay 1, rejects AirPlay 2 pairing, or fails the
//! AirPlay 2 handshake.

use crate::config::ProtocolMode;
use crate::protocol::hap::HapPairingState;

/// The active streaming protocol selected for a connected speaker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveProtocol {
    AirPlay2,
    AirPlay1Raop,
}

impl ActiveProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::AirPlay2 => "AirPlay 2 (HAP)",
            Self::AirPlay1Raop => "AirPlay 1 (RAOP fallback)",
        }
    }

    pub fn to_protocol_mode(self) -> ProtocolMode {
        match self {
            Self::AirPlay2 => ProtocolMode::ForceAirPlay2,
            Self::AirPlay1Raop => ProtocolMode::ForceAirPlay1,
        }
    }
}

/// Reason an AirPlay 2 connection attempt fell back to AirPlay 1 (RAOP).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FallbackReason {
    DeviceAirPlay1Only,
    PairingRejected(String),
    HandshakeFailed(String),
    UserForcedRaop,
}

/// Result of attempting to negotiate the streaming protocol for a target speaker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolSelection {
    pub active: ActiveProtocol,
    pub fallback_reason: Option<FallbackReason>,
    pub pairing_state: HapPairingState,
}

/// Resolves which protocol to try first given the user's per-device preference
/// and the device's advertised AirPlay 2 capability.
pub fn initial_protocol(mode: ProtocolMode, supports_airplay2: bool) -> ActiveProtocol {
    match mode {
        ProtocolMode::ForceAirPlay1 => ActiveProtocol::AirPlay1Raop,
        ProtocolMode::ForceAirPlay2 => ActiveProtocol::AirPlay2,
        ProtocolMode::Auto => {
            if supports_airplay2 {
                ActiveProtocol::AirPlay2
            } else {
                ActiveProtocol::AirPlay1Raop
            }
        }
    }
}

/// Computes the next protocol action when an AirPlay 2 attempt fails.
///
/// In `ProtocolMode::Auto`, this seamlessly falls back to `ActiveProtocol::AirPlay1Raop`.
/// In `ProtocolMode::ForceAirPlay2`, it returns `None` so the caller surfaces the error.
pub fn fallback_on_airplay2_failure(
    mode: ProtocolMode,
    reason: FallbackReason,
) -> Option<ProtocolSelection> {
    match mode {
        ProtocolMode::Auto => Some(ProtocolSelection {
            active: ActiveProtocol::AirPlay1Raop,
            fallback_reason: Some(reason),
            pairing_state: HapPairingState::Unpaired,
        }),
        ProtocolMode::ForceAirPlay1 => Some(ProtocolSelection {
            active: ActiveProtocol::AirPlay1Raop,
            fallback_reason: Some(FallbackReason::UserForcedRaop),
            pairing_state: HapPairingState::Unpaired,
        }),
        ProtocolMode::ForceAirPlay2 => None,
    }
}

/// Maps a linear `[0.0, 1.0]` volume level and mute flag to AirPlay 2 `volume: db`.
pub fn linear_to_airplay2_db(volume: f32, muted: bool) -> f32 {
    if muted || !volume.is_finite() || volume <= 0.0001 {
        return -144.0;
    }
    let clamped = volume.clamp(0.0, 1.0);
    -30.0 + clamped * 30.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_mode_prefers_airplay2_when_supported() {
        assert_eq!(
            initial_protocol(ProtocolMode::Auto, true),
            ActiveProtocol::AirPlay2
        );
        assert_eq!(
            initial_protocol(ProtocolMode::Auto, false),
            ActiveProtocol::AirPlay1Raop
        );
    }

    #[test]
    fn force_modes_override_capability_detection() {
        assert_eq!(
            initial_protocol(ProtocolMode::ForceAirPlay1, true),
            ActiveProtocol::AirPlay1Raop
        );
        assert_eq!(
            initial_protocol(ProtocolMode::ForceAirPlay2, false),
            ActiveProtocol::AirPlay2
        );
    }

    #[test]
    fn auto_mode_falls_back_to_raop_on_handshake_failure() {
        let sel = fallback_on_airplay2_failure(
            ProtocolMode::Auto,
            FallbackReason::HandshakeFailed("403 Forbidden".into()),
        )
        .expect("auto mode must fall back");
        assert_eq!(sel.active, ActiveProtocol::AirPlay1Raop);
        assert!(matches!(
            sel.fallback_reason,
            Some(FallbackReason::HandshakeFailed(_))
        ));
    }

    #[test]
    fn force_airplay2_does_not_fall_back() {
        assert!(fallback_on_airplay2_failure(
            ProtocolMode::ForceAirPlay2,
            FallbackReason::PairingRejected("rejected".into()),
        )
        .is_none());
    }

    #[test]
    fn airplay2_volume_db_bounds() {
        assert_eq!(linear_to_airplay2_db(0.5, true), -144.0);
        assert_eq!(linear_to_airplay2_db(0.0, false), -144.0);
        assert!((linear_to_airplay2_db(1.0, false) - 0.0).abs() < f32::EPSILON);
    }
}
