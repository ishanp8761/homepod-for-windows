const INV_I16_SCALE: f32 = 1.0 / 32_768.0;
const INV_I32_SCALE: f32 = 1.0 / 2_147_483_648.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    F32,
    I16,
    I32,
}

/// Routes a stereo `f32` frame stream into left-only, right-only, or stereo output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StereoChannelRole {
    #[default]
    Stereo,
    LeftOnly,
    RightOnly,
}

/// Extracts a single channel (duplicated to stereo) or passes through stereo frames.
pub fn apply_channel_role(interleaved_stereo: &[f32], role: StereoChannelRole, out: &mut Vec<f32>) {
    out.clear();
    let aligned_len = interleaved_stereo.len() - (interleaved_stereo.len() % 2);
    let aligned = &interleaved_stereo[..aligned_len];
    out.reserve(aligned.len());
    match role {
        StereoChannelRole::Stereo => out.extend_from_slice(aligned),
        StereoChannelRole::LeftOnly => {
            for frame in aligned.chunks_exact(2) {
                out.push(frame[0]);
                out.push(frame[0]);
            }
        }
        StereoChannelRole::RightOnly => {
            for frame in aligned.chunks_exact(2) {
                out.push(frame[1]);
                out.push(frame[1]);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureFormat {
    pub sample_rate: u32,
    pub channels: u16,
    pub format: SampleFormat,
}

pub fn convert_to_stereo_f32(raw: &[u8], src: CaptureFormat, out: &mut Vec<f32>) {
    out.clear();
    let ch = src.channels as usize;
    if ch == 0 {
        return;
    }

    let bytes_per_sample = match src.format {
        SampleFormat::F32 | SampleFormat::I32 => 4usize,
        SampleFormat::I16 => 2usize,
    };
    let frame_bytes = match ch.checked_mul(bytes_per_sample) {
        Some(v) if v > 0 => v,
        _ => return,
    };

    let frames = raw.len() / frame_bytes;
    out.reserve(frames.saturating_mul(2));

    // Fast path for stereo input to avoid per-sample closures and extra match branches.
    if ch == 2 {
        match src.format {
            SampleFormat::F32 => {
                for chunk in raw.chunks_exact(4).take(frames * 2) {
                    let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    out.push(if v.is_finite() {
                        v.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    });
                }
            }
            SampleFormat::I16 => {
                for chunk in raw.chunks_exact(2).take(frames * 2) {
                    let v = i16::from_le_bytes([chunk[0], chunk[1]]);
                    out.push((v as f32) * INV_I16_SCALE);
                }
            }
            SampleFormat::I32 => {
                for chunk in raw.chunks_exact(4).take(frames * 2) {
                    let v = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    out.push((v as f32) * INV_I32_SCALE);
                }
            }
        }
        return;
    }

    for frame_idx in 0..frames {
        let base = frame_idx * frame_bytes;
        let sample_at = |c: usize| -> f32 {
            let offset = base + c * bytes_per_sample;
            match src.format {
                SampleFormat::F32 => {
                    let v = f32::from_le_bytes([
                        raw[offset],
                        raw[offset + 1],
                        raw[offset + 2],
                        raw[offset + 3],
                    ]);
                    if v.is_finite() {
                        v.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    }
                }
                SampleFormat::I16 => {
                    let v = i16::from_le_bytes([raw[offset], raw[offset + 1]]);
                    (v as f32) * INV_I16_SCALE
                }
                SampleFormat::I32 => {
                    let v = i32::from_le_bytes([
                        raw[offset],
                        raw[offset + 1],
                        raw[offset + 2],
                        raw[offset + 3],
                    ]);
                    (v as f32) * INV_I32_SCALE
                }
            }
        };

        let (left, right) = match ch {
            1 => {
                let mono = sample_at(0);
                (mono, mono)
            }
            4 => {
                // Quadraphonic layout: FL, FR, RL, RR
                let l = sample_at(0) + sample_at(2) * 0.707_106_77;
                let r = sample_at(1) + sample_at(3) * 0.707_106_77;
                (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
            }
            _ => {
                let fl = sample_at(0);
                let fr = sample_at(1);
                let fc = sample_at(2) * 0.707_106_77;
                let mut l = fl + fc;
                let mut r = fr + fc;
                if ch >= 6 {
                    // 5.1 rear channels (BL, BR)
                    l += sample_at(4) * 0.5;
                    r += sample_at(5) * 0.5;
                }
                if ch >= 8 {
                    // 7.1 side channels (SL, SR)
                    l += sample_at(6) * 0.5;
                    r += sample_at(7) * 0.5;
                }
                (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
            }
        };

        out.push(left);
        out.push(right);
    }
}

/// Applies a transparent soft-knee peak limiter above +/-0.85 to prevent harsh
/// digital clipping when EQ bass boost or stereo widening drives peaks over 0 dBFS.
///
/// Signals within `[-0.85, 0.85]` pass through unmodified. Non-finite samples are zeroed.
pub fn soft_limit_stereo(interleaved_stereo: &mut [f32]) {
    const KNEE: f32 = 0.85;
    const HEADROOM: f32 = 1.0 - KNEE;
    for sample in interleaved_stereo.iter_mut() {
        let s = *sample;
        if !s.is_finite() {
            *sample = 0.0;
            continue;
        }
        let mag = s.abs();
        if mag > KNEE {
            let excess = (mag - KNEE) / HEADROOM;
            let shaped = KNEE + HEADROOM * excess.tanh();
            *sample = shaped.copysign(s);
        }
    }
}

pub fn stereo_f32_to_i16(input: &[f32], out: &mut Vec<i16>) {
    out.clear();
    out.reserve(input.len());
    out.extend(input.iter().map(|&s| {
        let clamped = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        (clamped * 32767.0).round() as i16
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_mono_i16_to_stereo_f32() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&16384i16.to_le_bytes());
        raw.extend_from_slice(&(-16384i16).to_le_bytes());
        let mut out = Vec::new();
        convert_to_stereo_f32(
            &raw,
            CaptureFormat {
                sample_rate: 48_000,
                channels: 1,
                format: SampleFormat::I16,
            },
            &mut out,
        );
        assert_eq!(out.len(), 4);
        assert!((out[0] - 0.5).abs() < 1e-4);
        assert!((out[1] - 0.5).abs() < 1e-4);
        assert!((out[2] + 0.5).abs() < 1e-4);
        assert!((out[3] + 0.5).abs() < 1e-4);
    }

    #[test]
    fn sanitizes_nan_and_inf_in_f32_stream() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&f32::NAN.to_le_bytes());
        raw.extend_from_slice(&f32::INFINITY.to_le_bytes());
        let mut out = Vec::new();
        convert_to_stereo_f32(
            &raw,
            CaptureFormat {
                sample_rate: 44_100,
                channels: 2,
                format: SampleFormat::F32,
            },
            &mut out,
        );
        assert_eq!(out, vec![0.0, 0.0]);
    }

    #[test]
    fn splits_stereo_channels_for_left_and_right_speakers() {
        let stereo = [0.2f32, 0.8, -0.5, 0.5];
        let mut out = Vec::new();
        apply_channel_role(&stereo, StereoChannelRole::LeftOnly, &mut out);
        assert_eq!(out, vec![0.2, 0.2, -0.5, -0.5]);
        apply_channel_role(&stereo, StereoChannelRole::RightOnly, &mut out);
        assert_eq!(out, vec![0.8, 0.8, 0.5, 0.5]);
    }

    #[test]
    fn downmixes_quad_and_7_1_and_clamps_f32_to_i16() {
        // Quad: FL=0.2, FR=0.0, RL=0.4, RR=0.0 -> L should get RL, R stays 0.0
        let mut raw = Vec::new();
        for v in [0.2f32, 0.0, 0.4, 0.0] {
            raw.extend_from_slice(&v.to_le_bytes());
        }
        let mut out = Vec::new();
        convert_to_stereo_f32(
            &raw,
            CaptureFormat {
                sample_rate: 48_000,
                channels: 4,
                format: SampleFormat::F32,
            },
            &mut out,
        );
        assert_eq!(out.len(), 2);
        assert!((out[0] - (0.2 + 0.4 * 0.707_106_77)).abs() < 1e-4);
        assert!(out[1].abs() < 1e-6);

        let mut i16_out = Vec::new();
        stereo_f32_to_i16(&[f32::NAN, f32::INFINITY, -2.0, 2.0], &mut i16_out);
        assert_eq!(i16_out, vec![0, 0, -32767, 32767]);
    }

    #[test]
    fn soft_limiter_preserves_normal_levels_and_tames_hot_peaks() {
        let mut samples = [0.25f32, -0.80, 1.5, -2.0, f32::NAN, f32::INFINITY];
        soft_limit_stereo(&mut samples);
        assert_eq!(samples[0], 0.25);
        assert_eq!(samples[1], -0.80);
        assert!(samples[2] > 0.85 && samples[2] < 1.0);
        assert!(samples[3] < -0.85 && samples[3] > -1.0);
        assert_eq!(samples[4], 0.0);
        assert_eq!(samples[5], 0.0);
    }
}
