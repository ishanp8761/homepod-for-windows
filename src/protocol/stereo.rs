//! Stereo-pair routing and clock synchronization protocol metadata.
//!
//! Note: Native Apple HomePod stereo-pair grouping and AirPlay 2 PTP (IEEE 1588)
//! require proprietary HAP/FairPlay pairing. This module provides honest types
//! for L/R channel routing and reporting the active sync protocol.

use crate::audio::converter::StereoChannelRole;

/// Standard IEEE 1588 PTP event UDP port used by AirPlay 2 multi-room sync.
pub const PTP_EVENT_PORT: u16 = 319;
/// Standard IEEE 1588 PTP general UDP port used by AirPlay 2 multi-room sync.
pub const PTP_GENERAL_PORT: u16 = 320;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SyncProtocol {
    #[default]
    NtpRaopV1,
    PtpIeee1588Planned,
}

impl SyncProtocol {
    pub fn label(self) -> &'static str {
        match self {
            Self::NtpRaopV1 => "NTP (RAOP / AirPlay 1)",
            Self::PtpIeee1588Planned => "PTP IEEE 1588 (planned — requires AirPlay 2)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StereoPairRoute {
    pub host: String,
    pub port: u16,
    pub role: StereoChannelRole,
    pub offset_ms: i32,
}

impl StereoPairRoute {
    pub fn new(host: impl Into<String>, port: u16, role: StereoChannelRole) -> Self {
        Self {
            host: host.into(),
            port,
            role,
            offset_ms: 0,
        }
    }

    pub fn with_offset_ms(mut self, offset_ms: i32) -> Self {
        self.offset_ms = offset_ms.clamp(-500, 500);
        self
    }
}

/// AirPlay 2 multi-room / stereo-pair group descriptor used in `SETUP` / `RECORD` / `SETPEERS`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AirPlay2GroupDescriptor {
    pub group_uuid: String,
    pub members: Vec<StereoPairRoute>,
    pub sync_protocol: SyncProtocol,
}

impl AirPlay2GroupDescriptor {
    pub fn new(group_uuid: impl Into<String>, members: Vec<StereoPairRoute>) -> Self {
        Self {
            group_uuid: group_uuid.into(),
            members,
            sync_protocol: SyncProtocol::PtpIeee1588Planned,
        }
    }

    pub fn member_hosts(&self) -> Vec<&str> {
        self.members.iter().map(|m| m.host.as_str()).collect()
    }
}

/// Lightweight PTP (IEEE 1588) / NTP clock offset and drift tracker for multi-room sync.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ClockSyncState {
    pub offset_ns: i64,
    pub drift_ppm: f64,
}

impl ClockSyncState {
    pub fn update_offset(&mut self, measured_offset_ns: i64) {
        let delta = measured_offset_ns.saturating_sub(self.offset_ns);
        self.offset_ns = self.offset_ns.saturating_add(delta / 2);
    }

    pub fn update_drift_ppm(&mut self, measured_ppm: f64) {
        if measured_ppm.is_finite() {
            let clamped = measured_ppm.clamp(-500.0, 500.0);
            self.drift_ppm = self.drift_ppm * 0.75 + clamped * 0.25;
        }
    }

    pub fn offset_ms(&self) -> f64 {
        self.offset_ns as f64 / 1_000_000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_sync_protocol_is_honest_ntp_raop() {
        assert_eq!(SyncProtocol::default(), SyncProtocol::NtpRaopV1);
        assert!(SyncProtocol::NtpRaopV1.label().contains("NTP"));
    }

    #[test]
    fn stereo_pair_route_initializes_with_zero_offset_and_clamps() {
        let route = StereoPairRoute::new("192.168.1.50", 5000, StereoChannelRole::LeftOnly);
        assert_eq!(route.role, StereoChannelRole::LeftOnly);
        assert_eq!(route.offset_ms, 0);
        let bounded = route.with_offset_ms(9_999);
        assert_eq!(bounded.offset_ms, 500);

        let mut clock = ClockSyncState::default();
        clock.update_drift_ppm(f64::NAN);
        assert_eq!(clock.drift_ppm, 0.0);
        clock.update_drift_ppm(40.0);
        assert!((clock.drift_ppm - 10.0).abs() < 1e-6);
    }
}
