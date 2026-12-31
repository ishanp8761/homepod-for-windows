//! Zero-allocation real-time DSP: 5-band biquad graphic/parametric EQ and L/R balance.
//!
//! Designed to execute safely inside the real-time WASAPI audio callback thread:
//! - No heap allocations (`Vec`, `String`, `Box`) during `process_interleaved_stereo`.
//! - No mutex locks or blocking I/O.
//! - Uses RBJ Audio EQ Cookbook peaking biquad filters with Direct Form II Transposed state.

use std::f32::consts::PI;

pub const EQ_BAND_COUNT: usize = 5;
pub const EQ_BAND_FREQUENCIES_HZ: [f32; EQ_BAND_COUNT] = [60.0, 230.0, 910.0, 3_600.0, 14_000.0];
pub const MIN_EQ_GAIN_DB: f32 = -12.0;
pub const MAX_EQ_GAIN_DB: f32 = 12.0;
pub const DEFAULT_EQ_Q: f32 = 1.0;

/// Normalized biquad filter coefficients (`a0` normalized to 1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

impl Default for BiquadCoeffs {
    fn default() -> Self {
        Self::identity()
    }
}

impl BiquadCoeffs {
    /// Unity pass-through coefficients.
    pub const fn identity() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    /// Computes peaking EQ coefficients using the RBJ Audio EQ Cookbook formula.
    pub fn peaking_eq(sample_rate: f32, freq_hz: f32, q: f32, gain_db: f32) -> Self {
        if !sample_rate.is_finite()
            || !freq_hz.is_finite()
            || !q.is_finite()
            || !gain_db.is_finite()
        {
            return Self::identity();
        }
        let gain_db = gain_db.clamp(MIN_EQ_GAIN_DB, MAX_EQ_GAIN_DB);
        if gain_db.abs() < 0.01
            || sample_rate <= 0.0
            || freq_hz <= 0.0
            || freq_hz >= sample_rate * 0.49
        {
            return Self::identity();
        }
        let q = q.max(0.1);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let omega = 2.0 * PI * freq_hz / sample_rate;
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let alpha = sin_w / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w;
        let a2 = 1.0 - alpha / a;

        let inv_a0 = 1.0 / a0;
        Self {
            b0: b0 * inv_a0,
            b1: b1 * inv_a0,
            b2: b2 * inv_a0,
            a1: a1 * inv_a0,
            a2: a2 * inv_a0,
        }
    }
}

/// Direct Form II Transposed biquad filter state for one stereo channel pair.
#[derive(Debug, Clone, Copy, Default)]
struct StereoBiquadState {
    z1_l: f32,
    z2_l: f32,
    z1_r: f32,
    z2_r: f32,
}

impl StereoBiquadState {
    #[inline]
    fn process_sample(&mut self, coeffs: &BiquadCoeffs, left: f32, right: f32) -> (f32, f32) {
        let out_l = coeffs.b0 * left + self.z1_l;
        self.z1_l = coeffs.b1 * left - coeffs.a1 * out_l + self.z2_l;
        self.z2_l = coeffs.b2 * left - coeffs.a2 * out_l;

        let out_r = coeffs.b0 * right + self.z1_r;
        self.z1_r = coeffs.b1 * right - coeffs.a1 * out_r + self.z2_r;
        self.z2_r = coeffs.b2 * right - coeffs.a2 * out_r;

        (out_l, out_r)
    }

    fn reset(&mut self) {
        self.z1_l = 0.0;
        self.z2_l = 0.0;
        self.z1_r = 0.0;
        self.z2_r = 0.0;
    }

    #[inline]
    fn flush_denormals(&mut self) {
        const EPS: f32 = 1e-20;
        if self.z1_l.abs() < EPS {
            self.z1_l = 0.0;
        }
        if self.z2_l.abs() < EPS {
            self.z2_l = 0.0;
        }
        if self.z1_r.abs() < EPS {
            self.z1_r = 0.0;
        }
        if self.z2_r.abs() < EPS {
            self.z2_r = 0.0;
        }
    }
}

/// Zero-allocation stereo DSP chain: 5-band peaking EQ + L/R channel balance.
#[derive(Debug, Clone)]
pub struct StereoDsp {
    sample_rate: f32,
    enabled: bool,
    gains_db: [f32; EQ_BAND_COUNT],
    coeffs: [BiquadCoeffs; EQ_BAND_COUNT],
    states: [StereoBiquadState; EQ_BAND_COUNT],
    /// Channel balance in `[-1.0, 1.0]`: `-1.0` = hard left, `0.0` = center, `1.0` = hard right.
    balance: f32,
}

impl Default for StereoDsp {
    fn default() -> Self {
        Self::new(44_100.0)
    }
}

impl StereoDsp {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: if sample_rate.is_finite() && sample_rate > 0.0 {
                sample_rate
            } else {
                44_100.0
            },
            enabled: false,
            gains_db: [0.0; EQ_BAND_COUNT],
            coeffs: [BiquadCoeffs::identity(); EQ_BAND_COUNT],
            states: [StereoBiquadState::default(); EQ_BAND_COUNT],
            balance: 0.0,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.reset_state();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_band_gain_db(&mut self, band: usize, gain_db: f32) {
        if band >= EQ_BAND_COUNT {
            return;
        }
        let clamped = if gain_db.is_finite() {
            gain_db.clamp(MIN_EQ_GAIN_DB, MAX_EQ_GAIN_DB)
        } else {
            0.0
        };
        self.gains_db[band] = clamped;
        self.coeffs[band] = BiquadCoeffs::peaking_eq(
            self.sample_rate,
            EQ_BAND_FREQUENCIES_HZ[band],
            DEFAULT_EQ_Q,
            clamped,
        );
    }

    pub fn set_all_gains_db(&mut self, gains: [f32; EQ_BAND_COUNT]) {
        for (i, &g) in gains.iter().enumerate() {
            self.set_band_gain_db(i, g);
        }
    }

    pub fn gains_db(&self) -> [f32; EQ_BAND_COUNT] {
        self.gains_db
    }

    pub fn set_balance(&mut self, balance: f32) {
        self.balance = if balance.is_finite() {
            balance.clamp(-1.0, 1.0)
        } else {
            0.0
        };
    }

    pub fn balance(&self) -> f32 {
        self.balance
    }

    pub fn reset_state(&mut self) {
        for state in &mut self.states {
            state.reset();
        }
    }

    /// Processes interleaved stereo `f32` samples in-place with zero allocations.
    #[inline]
    pub fn process_interleaved_stereo(&mut self, samples: &mut [f32]) {
        let gain_l = if self.balance > 0.0 {
            1.0 - self.balance
        } else {
            1.0
        };
        let gain_r = if self.balance < 0.0 {
            1.0 + self.balance
        } else {
            1.0
        };

        let eq_active = self.enabled;
        let apply_balance = (gain_l - 1.0).abs() > 1e-6 || (gain_r - 1.0).abs() > 1e-6;
        if !eq_active && !apply_balance {
            return;
        }

        for frame in samples.chunks_exact_mut(2) {
            let mut l = if frame[0].is_finite() { frame[0] } else { 0.0 };
            let mut r = if frame[1].is_finite() { frame[1] } else { 0.0 };
            if eq_active {
                for band in 0..EQ_BAND_COUNT {
                    let (nl, nr) = self.states[band].process_sample(&self.coeffs[band], l, r);
                    l = nl;
                    r = nr;
                }
            }
            frame[0] = (l * gain_l).clamp(-1.0, 1.0);
            frame[1] = (r * gain_r).clamp(-1.0, 1.0);
        }

        if eq_active {
            // Flush subnormal filter states to zero to avoid x86 denormal CPU stalls during silence.
            for state in &mut self.states {
                state.flush_denormals();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_biquad_preserves_signal() {
        let mut dsp = StereoDsp::new(44_100.0);
        dsp.set_enabled(true);
        let mut buf = [0.25_f32, -0.5, 0.75, -0.1];
        let orig = buf;
        dsp.process_interleaved_stereo(&mut buf);
        for (a, b) in buf.iter().zip(orig.iter()) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    #[test]
    fn balance_hard_left_mutes_right_channel() {
        let mut dsp = StereoDsp::new(44_100.0);
        dsp.set_balance(-1.0);
        let mut buf = [0.5_f32, 0.5, -0.4, 0.8];
        dsp.process_interleaved_stereo(&mut buf);
        assert!((buf[0] - 0.5).abs() < 1e-6);
        assert!(buf[1].abs() < 1e-6);
        assert!((buf[2] + 0.4).abs() < 1e-6);
        assert!(buf[3].abs() < 1e-6);
    }

    #[test]
    fn eq_boost_increases_energy() {
        let mut dsp = StereoDsp::new(44_100.0);
        dsp.set_enabled(true);
        dsp.set_band_gain_db(2, 6.0);
        let mut buf = vec![0.0_f32; 200];
        for (i, frame) in buf.chunks_exact_mut(2).enumerate() {
            let s = 0.2 * (2.0 * PI * 910.0 * i as f32 / 44_100.0).sin();
            frame[0] = s;
            frame[1] = s;
        }
        let orig_energy: f32 = buf.iter().map(|x| x * x).sum();
        dsp.process_interleaved_stereo(&mut buf);
        let out_energy: f32 = buf.iter().map(|x| x * x).sum();
        assert!(out_energy > orig_energy);
    }

    #[test]
    fn non_finite_inputs_return_identity_and_zero_samples() {
        assert_eq!(
            BiquadCoeffs::peaking_eq(44_100.0, 910.0, f32::NAN, 6.0),
            BiquadCoeffs::identity()
        );
        let mut dsp = StereoDsp::new(44_100.0);
        dsp.set_enabled(true);
        dsp.set_band_gain_db(2, 6.0);
        let mut buf = [f32::NAN, f32::INFINITY, 0.25, -0.25];
        dsp.process_interleaved_stereo(&mut buf);
        assert!(buf.iter().all(|s| s.is_finite()));
    }
}
