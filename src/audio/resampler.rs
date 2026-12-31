/// Stateful, zero-allocation-per-call linear/Hermite stereo resampler.
///
/// Converts interleaved stereo `f32` audio from any source rate (e.g., 48 kHz, 96 kHz, 44.1 kHz)
/// to a target rate (44.1 kHz or 48 kHz). Uses 4-point Catmull-Rom / Hermite interpolation
/// for clean audio quality with minimal CPU overhead.
pub struct StereoResampler {
    in_rate: u32,
    out_rate: u32,
    phase: f64,
    // 4-frame stereo history window [x[-1], x[0], x[1], x[2]] for Hermite continuity across chunks
    history: [[f32; 2]; 3],
    has_history: bool,
}

impl StereoResampler {
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        Self {
            in_rate: in_rate.max(8_000),
            out_rate: out_rate.max(8_000),
            phase: 0.0,
            history: [[0.0; 2]; 3],
            has_history: false,
        }
    }

    /// Resample interleaved stereo `input` into `out` (cleared and reused by caller).
    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        out.clear();
        let in_frames = input.len() / 2;
        if in_frames == 0 {
            return;
        }

        // Fast pass-through when rates already match.
        if self.in_rate == self.out_rate {
            out.extend_from_slice(&input[..in_frames * 2]);
            return;
        }

        let step = (self.in_rate as f64) / (self.out_rate as f64);
        let expected_out = ((in_frames as f64) / step).ceil() as usize + 2;
        out.reserve(expected_out * 2);

        if !self.has_history {
            let first = [clean_sample(input[0]), clean_sample(input[1])];
            self.history = [first, first, first];
            self.has_history = true;
        }

        let frame_at = |idx: isize| -> [f32; 2] {
            if idx < 0 {
                let h_idx = (idx + 3).clamp(0, 2) as usize;
                self.history[h_idx]
            } else {
                let u = (idx as usize).min(in_frames - 1);
                [clean_sample(input[u * 2]), clean_sample(input[u * 2 + 1])]
            }
        };

        let limit = in_frames as f64;
        let last_frame = in_frames - 1;
        while self.phase < limit {
            let i0 = self.phase.floor() as isize;
            let t = (self.phase - (i0 as f64)) as f32;

            let (p0, p1, p2, p3) = if i0 >= 1 && (i0 as usize) + 2 <= last_frame {
                let base = (i0 as usize) - 1;
                (
                    [
                        clean_sample(input[base * 2]),
                        clean_sample(input[base * 2 + 1]),
                    ],
                    [
                        clean_sample(input[(base + 1) * 2]),
                        clean_sample(input[(base + 1) * 2 + 1]),
                    ],
                    [
                        clean_sample(input[(base + 2) * 2]),
                        clean_sample(input[(base + 2) * 2 + 1]),
                    ],
                    [
                        clean_sample(input[(base + 3) * 2]),
                        clean_sample(input[(base + 3) * 2 + 1]),
                    ],
                )
            } else {
                (
                    frame_at(i0 - 1),
                    frame_at(i0),
                    frame_at(i0 + 1),
                    frame_at(i0 + 2),
                )
            };

            let l = hermite(p0[0], p1[0], p2[0], p3[0], t).clamp(-1.0, 1.0);
            let r = hermite(p0[1], p1[1], p2[1], p3[1], t).clamp(-1.0, 1.0);
            out.push(l);
            out.push(r);

            self.phase += step;
        }

        self.phase -= limit;

        // Save last 3 input frames into history for the next chunk.
        if in_frames >= 3 {
            for (k, slot) in self.history.iter_mut().enumerate() {
                let f = in_frames - 3 + k;
                *slot = [clean_sample(input[f * 2]), clean_sample(input[f * 2 + 1])];
            }
        } else {
            for f in 0..in_frames {
                self.history.rotate_left(1);
                self.history[2] = [clean_sample(input[f * 2]), clean_sample(input[f * 2 + 1])];
            }
        }
    }
}

#[inline]
fn clean_sample(s: f32) -> f32 {
    if s.is_finite() {
        s
    } else {
        0.0
    }
}

#[inline]
fn hermite(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let c0 = y1;
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + c0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passthrough_preserves_exact_samples() {
        let mut rs = StereoResampler::new(44_100, 44_100);
        let input = vec![0.25, -0.25, 0.5, -0.5, 0.75, -0.75];
        let mut out = Vec::new();
        rs.process(&input, &mut out);
        assert_eq!(out, input);
    }

    #[test]
    fn downsamples_48k_to_44k1_with_accurate_frame_count() {
        let mut rs = StereoResampler::new(48_000, 44_100);
        // 1 second of 440 Hz stereo sine wave at 48 kHz
        let mut input = Vec::with_capacity(48_000 * 2);
        for i in 0..48_000 {
            let v = (2.0 * std::f32::consts::PI * 440.0 * (i as f32) / 48_000.0).sin() * 0.8;
            input.push(v);
            input.push(v);
        }
        let mut out = Vec::new();
        rs.process(&input, &mut out);
        let out_frames = out.len() / 2;
        assert!(
            (out_frames as i32 - 44_100).abs() <= 2,
            "expected ~44100 frames, got {out_frames}"
        );
        // Verify amplitude stayed well within bounds
        let peak = out.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
        assert!((peak - 0.8).abs() < 0.05);
    }

    #[test]
    fn non_finite_input_does_not_poison_resampler_history() {
        let mut rs = StereoResampler::new(48_000, 44_100);
        let mut out = Vec::new();
        rs.process(&[f32::NAN, f32::INFINITY, 0.25, -0.25, 0.5, -0.5], &mut out);
        assert!(out.iter().all(|s| s.is_finite()));
        rs.process(&[0.5, -0.5, 0.5, -0.5, 0.5, -0.5], &mut out);
        assert!(out.iter().all(|s| s.is_finite()));
    }
}
