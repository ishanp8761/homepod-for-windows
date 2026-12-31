//! Zero-allocation real-time Dynamic Range Compression (DRC) / "Night Mode" limiter.
//!
//! Keeps quiet dialogue audible while smoothly compressing sudden loud peaks
//! (e.g. movie explosions). Safe to run inside the real-time WASAPI audio callback thread:
//! no heap allocations, no mutex locks, no blocking I/O.

/// Real-time stereo compressor / peak limiter with envelope follower.
#[derive(Debug, Clone)]
pub struct DynamicRangeCompressor {
    enabled: bool,
    /// Threshold in linear amplitude `(0.0, 1.0]`.
    threshold: f32,
    /// Compression ratio (`>= 1.0`). Higher values compress peaks harder.
    ratio: f32,
    /// Makeup gain applied after compression.
    makeup_gain: f32,
    /// Attack smoothing coefficient in `[0.0, 1.0)`.
    attack_coeff: f32,
    /// Release smoothing coefficient in `[0.0, 1.0)`.
    release_coeff: f32,
    /// Current tracked signal envelope.
    envelope: f32,
}

impl Default for DynamicRangeCompressor {
    fn default() -> Self {
        Self::night_mode(44_100.0)
    }
}

impl DynamicRangeCompressor {
    /// Creates a gentle "Night Mode" compressor preset.
    pub fn night_mode(sample_rate: f32) -> Self {
        let sr = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            44_100.0
        };
        let attack_coeff = (-1.0 / (0.005 * sr)).exp(); // 5 ms attack
        let release_coeff = (-1.0 / (0.120 * sr)).exp(); // 120 ms release
        Self {
            enabled: false,
            threshold: 0.25, // ~ -12 dBFS
            ratio: 4.0,
            makeup_gain: 1.5,
            attack_coeff,
            release_coeff,
            envelope: 0.0,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.envelope = 0.0;
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_threshold(&mut self, threshold: f32) {
        if threshold.is_finite() {
            self.threshold = threshold.clamp(0.05, 1.0);
        }
    }

    pub fn set_ratio(&mut self, ratio: f32) {
        if ratio.is_finite() {
            self.ratio = ratio.clamp(1.0, 20.0);
        }
    }

    pub fn set_makeup_gain(&mut self, gain: f32) {
        if gain.is_finite() {
            self.makeup_gain = gain.clamp(1.0, 4.0);
        }
    }

    pub fn reset(&mut self) {
        self.envelope = 0.0;
    }

    /// Processes interleaved stereo `f32` samples in-place with zero allocations.
    #[inline]
    pub fn process_interleaved_stereo(&mut self, samples: &mut [f32]) {
        if !self.enabled {
            return;
        }
        for frame in samples.chunks_exact_mut(2) {
            let l = if frame[0].is_finite() { frame[0] } else { 0.0 };
            let r = if frame[1].is_finite() { frame[1] } else { 0.0 };
            let peak = l.abs().max(r.abs());
            let coeff = if peak > self.envelope {
                self.attack_coeff
            } else {
                self.release_coeff
            };
            self.envelope = coeff * self.envelope + (1.0 - coeff) * peak;

            let gain = if self.envelope > self.threshold {
                let over = self.envelope / self.threshold;
                let compressed = over.powf((1.0 / self.ratio) - 1.0);
                compressed * self.makeup_gain
            } else {
                self.makeup_gain
            };

            frame[0] = (l * gain).clamp(-1.0, 1.0);
            frame[1] = (r * gain).clamp(-1.0, 1.0);
        }
        if self.envelope < 1e-20 {
            self.envelope = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_compressor_is_transparent() {
        let mut drc = DynamicRangeCompressor::night_mode(44_100.0);
        let mut buf = [0.2_f32, -0.3, 0.8, -0.9];
        let orig = buf;
        drc.process_interleaved_stereo(&mut buf);
        assert_eq!(buf, orig);
    }

    #[test]
    fn night_mode_boosts_quiet_and_limits_peaks() {
        let mut drc = DynamicRangeCompressor::night_mode(44_100.0);
        drc.set_enabled(true);
        let mut quiet = [0.05_f32, 0.05];
        drc.process_interleaved_stereo(&mut quiet);
        assert!(quiet[0] > 0.05);

        let mut loud = vec![0.95_f32; 200];
        drc.process_interleaved_stereo(&mut loud);
        assert!(loud.iter().all(|s| s.abs() <= 1.0));
    }

    #[test]
    fn non_finite_samples_do_not_poison_envelope() {
        let mut drc = DynamicRangeCompressor::night_mode(44_100.0);
        drc.set_enabled(true);
        let mut bad = [f32::NAN, f32::INFINITY, 0.2, -0.2];
        drc.process_interleaved_stereo(&mut bad);
        assert!(bad.iter().all(|s| s.is_finite()));
        assert_eq!(bad[0], 0.0);
        assert_eq!(bad[1], 0.0);
    }
}
