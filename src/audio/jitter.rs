//! Adaptive Wi-Fi jitter buffer target calculator (`100 ms – 3000 ms`).
//!
//! Defaults to automatic adaptive buffering based on observed packet-arrival jitter,
//! while allowing a manual override slider from 100 ms to 3,000 ms.

use crate::config::{MAX_LATENCY_MS, MIN_LATENCY_MS};

/// Computes the target ring-buffer latency in milliseconds.
#[derive(Debug, Clone, Copy)]
pub struct AdaptiveJitterBuffer {
    auto_mode: bool,
    manual_ms: u32,
    current_target_ms: u32,
    jitter_ewma_ms: f32,
}

impl Default for AdaptiveJitterBuffer {
    fn default() -> Self {
        Self {
            auto_mode: true,
            manual_ms: 500,
            current_target_ms: 350,
            jitter_ewma_ms: 10.0,
        }
    }
}

impl AdaptiveJitterBuffer {
    pub fn set_auto_mode(&mut self, auto: bool) {
        self.auto_mode = auto;
        if !auto {
            self.current_target_ms = self.manual_ms.clamp(MIN_LATENCY_MS, MAX_LATENCY_MS);
        }
    }

    pub fn is_auto_mode(&self) -> bool {
        self.auto_mode
    }

    pub fn set_manual_ms(&mut self, ms: u32) {
        self.manual_ms = ms.clamp(MIN_LATENCY_MS, MAX_LATENCY_MS);
        if !self.auto_mode {
            self.current_target_ms = self.manual_ms;
        }
    }

    pub fn target_ms(&self) -> u32 {
        self.current_target_ms
    }

    /// Feeds a measured network jitter sample in milliseconds and updates the adaptive target.
    pub fn observe_jitter_ms(&mut self, sample_ms: f32) -> u32 {
        if !sample_ms.is_finite() || sample_ms < 0.0 {
            return self.current_target_ms;
        }
        let clamped_sample = sample_ms.min(5_000.0);
        self.jitter_ewma_ms = self.jitter_ewma_ms * 0.85 + clamped_sample * 0.15;
        if self.auto_mode {
            // Base 150 ms + 4x smoothed jitter, clamped to [100, 3000] ms.
            let desired = (150.0 + self.jitter_ewma_ms * 4.0).round() as u32;
            self.current_target_ms = desired.clamp(MIN_LATENCY_MS, MAX_LATENCY_MS);
        }
        self.current_target_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_mode_grows_with_jitter_and_clamps() {
        let mut jb = AdaptiveJitterBuffer::default();
        let low = jb.observe_jitter_ms(5.0);
        let mut high = low;
        for _ in 0..30 {
            high = jb.observe_jitter_ms(200.0);
        }
        assert!(high > low);
        assert!(high <= MAX_LATENCY_MS);
    }

    #[test]
    fn manual_mode_overrides_jitter() {
        let mut jb = AdaptiveJitterBuffer::default();
        jb.set_auto_mode(false);
        jb.set_manual_ms(250);
        assert_eq!(jb.observe_jitter_ms(500.0), 250);
    }

    #[test]
    fn extreme_spike_cannot_poison_ewma_with_infinity() {
        let mut jb = AdaptiveJitterBuffer::default();
        let after_spike = jb.observe_jitter_ms(f32::MAX);
        assert!(after_spike <= MAX_LATENCY_MS);
        let mut settled = after_spike;
        for _ in 0..40 {
            settled = jb.observe_jitter_ms(0.0);
        }
        assert!(settled < MAX_LATENCY_MS);
    }
}
