//! Self-healing auto-reconnect state machine for AirPlay/RAOP streams.
//!
//! Monitors RTSP heartbeat timeouts and consecutive packet-loss bursts, then
//! schedules clean reconnection attempts using bounded exponential backoff.

use std::time::Duration;

pub const DEFAULT_INITIAL_BACKOFF_MS: u64 = 500;
pub const DEFAULT_MAX_BACKOFF_MS: u64 = 15_000;
pub const DEFAULT_MAX_HEARTBEAT_MISSES: u32 = 3;
pub const DEFAULT_PACKET_LOSS_THRESHOLD: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    ReconnectRequired,
}

/// Tracks stream health and computes bounded exponential backoff delays.
#[derive(Debug, Clone)]
pub struct ReconnectController {
    initial_backoff_ms: u64,
    max_backoff_ms: u64,
    max_heartbeat_misses: u32,
    packet_loss_threshold: f32,
    consecutive_attempts: u32,
    heartbeat_misses: u32,
}

impl Default for ReconnectController {
    fn default() -> Self {
        Self {
            initial_backoff_ms: DEFAULT_INITIAL_BACKOFF_MS,
            max_backoff_ms: DEFAULT_MAX_BACKOFF_MS,
            max_heartbeat_misses: DEFAULT_MAX_HEARTBEAT_MISSES,
            packet_loss_threshold: DEFAULT_PACKET_LOSS_THRESHOLD,
            consecutive_attempts: 0,
            heartbeat_misses: 0,
        }
    }
}

impl ReconnectController {
    pub fn record_heartbeat_ok(&mut self) {
        self.heartbeat_misses = 0;
        self.consecutive_attempts = 0;
    }

    pub fn record_heartbeat_miss(&mut self) -> HealthStatus {
        self.heartbeat_misses = self.heartbeat_misses.saturating_add(1);
        if self.heartbeat_misses >= self.max_heartbeat_misses {
            HealthStatus::ReconnectRequired
        } else {
            HealthStatus::Degraded
        }
    }

    pub fn evaluate_packet_loss(&self, loss_ratio: f32) -> HealthStatus {
        if !loss_ratio.is_finite() || loss_ratio <= 0.0 {
            return HealthStatus::Healthy;
        }
        if loss_ratio >= self.packet_loss_threshold {
            HealthStatus::ReconnectRequired
        } else if loss_ratio >= self.packet_loss_threshold * 0.5 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        }
    }

    /// Returns the delay before the next reconnect attempt and increments the counter.
    pub fn next_backoff(&mut self) -> Duration {
        let shift = self.consecutive_attempts.min(16);
        let factor = 1_u64.checked_shl(shift).unwrap_or(u64::MAX);
        let ms = self
            .initial_backoff_ms
            .saturating_mul(factor)
            .min(self.max_backoff_ms);
        self.consecutive_attempts = self.consecutive_attempts.saturating_add(1);
        Duration::from_millis(ms)
    }

    pub fn consecutive_attempts(&self) -> u32 {
        self.consecutive_attempts
    }

    pub fn reset(&mut self) {
        self.consecutive_attempts = 0;
        self.heartbeat_misses = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_doubles_and_caps_at_max() {
        let mut rc = ReconnectController::default();
        assert_eq!(rc.next_backoff(), Duration::from_millis(500));
        assert_eq!(rc.next_backoff(), Duration::from_millis(1_000));
        assert_eq!(rc.next_backoff(), Duration::from_millis(2_000));
        for _ in 0..10 {
            let d = rc.next_backoff();
            assert!(d <= Duration::from_millis(DEFAULT_MAX_BACKOFF_MS));
        }
        rc.record_heartbeat_ok();
        assert_eq!(rc.consecutive_attempts(), 0);
    }

    #[test]
    fn heartbeat_misses_trigger_reconnect() {
        let mut rc = ReconnectController::default();
        assert_eq!(rc.record_heartbeat_miss(), HealthStatus::Degraded);
        assert_eq!(rc.record_heartbeat_miss(), HealthStatus::Degraded);
        assert_eq!(rc.record_heartbeat_miss(), HealthStatus::ReconnectRequired);
    }

    #[test]
    fn packet_loss_threshold_triggers_reconnect() {
        let rc = ReconnectController::default();
        assert_eq!(rc.evaluate_packet_loss(0.01), HealthStatus::Healthy);
        assert_eq!(rc.evaluate_packet_loss(0.15), HealthStatus::Degraded);
        assert_eq!(
            rc.evaluate_packet_loss(0.30),
            HealthStatus::ReconnectRequired
        );
    }
}
