//! Zero-allocation stereo widening and lightweight crossfeed DSP.
//!
//! Uses Mid/Side decomposition to widen or narrow the stereo image and optional
//! subtle L/R crossfeed to make single-speaker playback sound fuller.

/// Real-time stereo widener and crossfeed processor.
#[derive(Debug, Clone, Copy)]
pub struct StereoWidener {
    enabled: bool,
    /// Stereo width factor: `0.0` = mono, `1.0` = normal, `> 1.0` = widened (clamped to `2.0`).
    width: f32,
    /// Crossfeed blend in `[0.0, 0.5]`.
    crossfeed: f32,
}

impl Default for StereoWidener {
    fn default() -> Self {
        Self {
            enabled: false,
            width: 1.0,
            crossfeed: 0.0,
        }
    }
}

impl StereoWidener {
    pub fn new(width: f32, crossfeed: f32) -> Self {
        let mut s = Self::default();
        s.set_width(width);
        s.set_crossfeed(crossfeed);
        s
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_width(&mut self, width: f32) {
        if width.is_finite() {
            self.width = width.clamp(0.0, 2.0);
        }
    }

    pub fn width(&self) -> f32 {
        self.width
    }

    pub fn set_crossfeed(&mut self, crossfeed: f32) {
        if crossfeed.is_finite() {
            self.crossfeed = crossfeed.clamp(0.0, 0.5);
        }
    }

    pub fn crossfeed(&self) -> f32 {
        self.crossfeed
    }

    /// Processes interleaved stereo `f32` samples in-place with zero allocations.
    #[inline]
    pub fn process_interleaved_stereo(&mut self, samples: &mut [f32]) {
        if !self.enabled {
            return;
        }
        let width = self.width;
        let cf = self.crossfeed;
        if (width - 1.0).abs() < 1e-6 && cf.abs() < 1e-6 {
            return;
        }
        let dry = 1.0 - cf;

        for frame in samples.chunks_exact_mut(2) {
            let l = if frame[0].is_finite() { frame[0] } else { 0.0 };
            let r = if frame[1].is_finite() { frame[1] } else { 0.0 };

            // Optional lightweight crossfeed
            let xl = l * dry + r * cf;
            let xr = r * dry + l * cf;

            // Mid/Side widening
            let mid = 0.5 * (xl + xr);
            let side = 0.5 * (xl - xr) * width;

            frame[0] = (mid + side).clamp(-1.0, 1.0);
            frame[1] = (mid - side).clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_width_collapses_stereo_to_mono() {
        let mut w = StereoWidener::new(0.0, 0.0);
        w.set_enabled(true);
        let mut buf = [0.8_f32, -0.2];
        w.process_interleaved_stereo(&mut buf);
        assert!((buf[0] - 0.3).abs() < 1e-6);
        assert!((buf[1] - 0.3).abs() < 1e-6);
    }

    #[test]
    fn unity_width_without_crossfeed_preserves_signal() {
        let mut w = StereoWidener::new(1.0, 0.0);
        w.set_enabled(true);
        let mut buf = [0.4_f32, -0.6];
        let orig = buf;
        w.process_interleaved_stereo(&mut buf);
        assert!((buf[0] - orig[0]).abs() < 1e-6);
        assert!((buf[1] - orig[1]).abs() < 1e-6);
    }

    #[test]
    fn widener_sanitizes_non_finite_samples() {
        let mut w = StereoWidener::new(1.5, 0.1);
        w.set_enabled(true);
        let mut buf = [f32::NAN, f32::INFINITY, 0.4, -0.4];
        w.process_interleaved_stereo(&mut buf);
        assert!(buf.iter().all(|s| s.is_finite()));
        assert_eq!(buf[0], 0.0);
        assert_eq!(buf[1], 0.0);
    }
}
