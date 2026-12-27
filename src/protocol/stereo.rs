//! Stereo-pair routing and clock synchronization protocol metadata.
//!
//! Note: Native Apple HomePod stereo-pair grouping and AirPlay 2 PTP (IEEE 1588)
//! require proprietary HAP/FairPlay pairing. This module provides honest types
//! for L/R channel routing and reporting the active sync protocol.

use crate::audio::converter::StereoChannelRole;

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
    fn stereo_pair_route_initializes_with_zero_offset() {
        let route = StereoPairRoute::new("192.168.1.50", 5000, StereoChannelRole::LeftOnly);
        assert_eq!(route.role, StereoChannelRole::LeftOnly);
        assert_eq!(route.offset_ms, 0);
    }
}
