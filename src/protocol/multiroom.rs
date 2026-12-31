//! Multi-room audio frame fan-out primitives.
//!
//! Encodes each audio packet once into an `Arc<[u8]>` so multiple active RAOP
//! speaker sessions can share the encoded payload with zero duplicate encoding.

use crate::config::{linear_volume_to_raop_db, MAX_LATENCY_MS, MIN_LATENCY_MS};
use crate::protocol::discovery::DiscoveredDevice;
use std::sync::Arc;

pub const MIN_LATENCY_OFFSET_MS: i32 = -500;
pub const MAX_LATENCY_OFFSET_MS: i32 = 500;

/// Immutable encoded audio frame shared across all active multi-room outputs.
#[derive(Debug, Clone)]
pub struct SharedEncodedFrame {
    pub rtp_timestamp: u32,
    pub payload: Arc<[u8]>,
}

impl SharedEncodedFrame {
    pub fn from_bytes(rtp_timestamp: u32, bytes: &[u8]) -> Self {
        Self {
            rtp_timestamp,
            payload: Arc::from(bytes),
        }
    }
}

/// Per-speaker configuration for simultaneous multi-room streaming.
#[derive(Debug, Clone)]
pub struct MultiRoomTarget {
    pub device: DiscoveredDevice,
    pub volume: f32,
    pub muted: bool,
    pub latency_offset_ms: i32,
    pub enabled: bool,
}

impl MultiRoomTarget {
    pub fn new(device: DiscoveredDevice, volume: f32) -> Self {
        let safe_volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            device,
            volume: safe_volume,
            muted: false,
            latency_offset_ms: 0,
            enabled: true,
        }
    }

    pub fn set_latency_offset_ms(&mut self, offset_ms: i32) {
        self.latency_offset_ms = offset_ms.clamp(MIN_LATENCY_OFFSET_MS, MAX_LATENCY_OFFSET_MS);
    }

    pub fn effective_latency_ms(&self, base_latency_ms: u32) -> u32 {
        let adjusted = base_latency_ms as i64 + self.latency_offset_ms as i64;
        adjusted.clamp(MIN_LATENCY_MS as i64, MAX_LATENCY_MS as i64) as u32
    }

    pub fn raop_volume_db(&self) -> f32 {
        linear_volume_to_raop_db(self.volume, self.muted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::discovery::ProtocolCapability;

    fn mock_device(name: &str) -> DiscoveredDevice {
        DiscoveredDevice {
            id: name.to_string(),
            name: name.to_string(),
            model: "ShairportSync".into(),
            host: "127.0.0.1".into(),
            port: 5000,
            requires_password: false,
            capability: ProtocolCapability::RaopCompatible,
            is_manual: true,
        }
    }

    #[test]
    fn shared_frame_reuses_arc_allocation() {
        let frame = SharedEncodedFrame::from_bytes(44_100, &[1, 2, 3, 4]);
        let clone = frame.clone();
        assert!(Arc::ptr_eq(&frame.payload, &clone.payload));
        assert_eq!(clone.rtp_timestamp, 44_100);
    }

    #[test]
    fn target_clamps_latency_offset_and_volume() {
        let mut target = MultiRoomTarget::new(mock_device("Kitchen"), 1.5);
        assert!((target.volume - 1.0).abs() < f32::EPSILON);
        target.set_latency_offset_ms(-999);
        assert_eq!(target.latency_offset_ms, MIN_LATENCY_OFFSET_MS);
        assert_eq!(target.effective_latency_ms(300), MIN_LATENCY_MS);
        target.set_latency_offset_ms(200);
        assert_eq!(target.effective_latency_ms(500), 700);
        assert_eq!(target.effective_latency_ms(9_999), MAX_LATENCY_MS);

        let nan_target = MultiRoomTarget::new(mock_device("Hallway"), f32::NAN);
        assert_eq!(nan_target.volume, 0.0);
    }
}
// Arc<[u8]> enables zero-copy fan-out across active multi-room outputs.
