//! Silence Fast-Bypass detector for zero-waste DSP processing during idle audio.
//!
//! When audio remains below a near-inaudible RMS/peak threshold for a short
//! holdover window, the real-time pipeline skips EQ, DRC, stereo widening, and
//! voice ducking to eliminate unnecessary CPU/battery work. The very first
//! non-silent sample wakes the DSP chain with 0 ms latency.

/// Default sample magnitude threshold (~ -72 dBFS) below which a frame is silent.
pub const DEFAULT_BYPASS_THRESHOLD: f32 = 0.000_25;

/// Default consecutive silent packets (~200 ms at 44.1 kHz / 352 frames) before bypassing DSP.
pub const DEFAULT_HOLDOVER_BLOCKS: u32 = 25;

#[derive(Debug, Clone)]
pub struct SilenceFastBypass {
    threshold: f32,
    holdover_blocks: u32,
    silent_blocks: u32,
    bypassed: bool,
}

impl Default for SilenceFastBypass {
    fn default() -> Self {
        Self::new(DEFAULT_BYPASS_THRESHOLD, DEFAULT_HOLDOVER_BLOCKS)
    }
}

impl SilenceFastBypass {
    pub fn new(threshold: f32, holdover_blocks: u32) -> Self {
        let clean_threshold = if threshold.is_finite() && threshold >= 0.0 {
            threshold
        } else {
            DEFAULT_BYPASS_THRESHOLD
        };
        Self {
            threshold: clean_threshold,
            holdover_blocks: holdover_blocks.max(1),
            silent_blocks: 0,
            bypassed: false,
        }
    }

    /// Inspects an interleaved stereo block and returns `true` if DSP can be bypassed.
    ///
    /// Any finite sample exceeding `threshold` immediately wakes the chain (`false`).
    pub fn observe_block(&mut self, interleaved_stereo: &[f32]) -> bool {
        let has_signal = interleaved_stereo
            .iter()
            .any(|&s| s.is_finite() && s.abs() > self.threshold);

        if has_signal {
            self.silent_blocks = 0;
            self.bypassed = false;
            return false;
        }

        self.silent_blocks = self.silent_blocks.saturating_add(1);
        if self.silent_blocks >= self.holdover_blocks {
            self.bypassed = true;
        }
        self.bypassed
    }

    pub fn is_bypassed(&self) -> bool {
        self.bypassed
    }

    pub fn reset(&mut self) {
        self.silent_blocks = 0;
        self.bypassed = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enters_bypass_after_holdover_and_wakes_instantly() {
        let mut detector = SilenceFastBypass::new(0.001, 3);
        let silence = [0.0f32; 64];
        let signal = [0.0, 0.0, 0.05, -0.05];

        assert!(!detector.observe_block(&silence));
        assert!(!detector.observe_block(&silence));
        assert!(detector.observe_block(&silence));
        assert!(detector.is_bypassed());

        // Single non-silent block must wake with zero latency.
        assert!(!detector.observe_block(&signal));
        assert!(!detector.is_bypassed());
    }

    #[test]
    fn treats_non_finite_samples_as_silent_without_panicking() {
        let mut detector = SilenceFastBypass::new(f32::NAN, 0);
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0];
        assert!(detector.observe_block(&bad));
        detector.reset();
        assert!(!detector.is_bypassed());
    }
}
