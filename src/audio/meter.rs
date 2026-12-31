//! Lock-free stereo peak/RMS level metering and 0-100 stream health scoring.
//!
//! Provides immediate visual confirmation that live audio is actually flowing
//! through the capture -> DSP -> RAOP pipeline, flags digital clipping, and
//! condenses network/buffer diagnostics into a single intuitive health score.

use std::sync::atomic::{AtomicU32, Ordering};

const CLIP_THRESHOLD: f32 = 0.995;
const PACK_SCALE: f32 = 1000.0;
const PACK_MASK: u32 = 0x3FF; // 10 bits -> 0..=1023 (we clamp to 0..=1000)
const CLIP_BIT: u32 = 1 << 20;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StereoLevel {
    pub peak_l: f32,
    pub peak_r: f32,
    pub rms_l: f32,
    pub rms_r: f32,
    pub clipped: bool,
}

/// Computes stereo peak, RMS, and clipping flag over an interleaved stereo slice.
pub fn analyze_stereo_block(interleaved_stereo: &[f32]) -> StereoLevel {
    let mut peak_l = 0.0f32;
    let mut peak_r = 0.0f32;
    let mut sum_sq_l = 0.0f32;
    let mut sum_sq_r = 0.0f32;
    let mut frames = 0u32;

    for frame in interleaved_stereo.chunks_exact(2) {
        let l = if frame[0].is_finite() {
            frame[0].abs()
        } else {
            0.0
        };
        let r = if frame[1].is_finite() {
            frame[1].abs()
        } else {
            0.0
        };
        if l > peak_l {
            peak_l = l;
        }
        if r > peak_r {
            peak_r = r;
        }
        sum_sq_l += l * l;
        sum_sq_r += r * r;
        frames += 1;
    }

    if frames == 0 {
        return StereoLevel::default();
    }

    let inv = 1.0 / frames as f32;
    StereoLevel {
        peak_l: peak_l.clamp(0.0, 1.0),
        peak_r: peak_r.clamp(0.0, 1.0),
        rms_l: (sum_sq_l * inv).sqrt().clamp(0.0, 1.0),
        rms_r: (sum_sq_r * inv).sqrt().clamp(0.0, 1.0),
        clipped: peak_l >= CLIP_THRESHOLD || peak_r >= CLIP_THRESHOLD,
    }
}

/// Lock-free atomic stereo meter readable from the UI thread without contention.
#[derive(Debug, Default)]
pub struct AtomicStereoMeter {
    packed: AtomicU32,
}

impl AtomicStereoMeter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn store(&self, level: StereoLevel) {
        let l = ((level.peak_l.clamp(0.0, 1.0) * PACK_SCALE).round() as u32).min(1000);
        let r = ((level.peak_r.clamp(0.0, 1.0) * PACK_SCALE).round() as u32).min(1000);
        let clip = if level.clipped { CLIP_BIT } else { 0 };
        let word = (l & PACK_MASK) | ((r & PACK_MASK) << 10) | clip;
        self.packed.store(word, Ordering::Relaxed);
    }

    pub fn load(&self) -> (f32, f32, bool) {
        let word = self.packed.load(Ordering::Relaxed);
        let l = (word & PACK_MASK).min(1000) as f32 / PACK_SCALE;
        let r = ((word >> 10) & PACK_MASK).min(1000) as f32 / PACK_SCALE;
        let clipped = (word & CLIP_BIT) != 0;
        (l, r, clipped)
    }

    pub fn reset(&self) {
        self.packed.store(0, Ordering::Relaxed);
    }
}

/// Computes a 0-100 stream health score from buffer and network telemetry.
///
/// - 90-100: Rock-solid stream
/// - 70-89: Minor Wi-Fi jitter or occasional recovery
/// - <70: Audible risk (underruns, heavy retransmits, or elevated jitter)
pub fn compute_stream_health_score(
    overruns: u64,
    underruns: u64,
    retransmits: u64,
    jitter_ms: u32,
    target_latency_ms: u32,
) -> u8 {
    let mut score: i32 = 100;
    // Underruns directly risk audible dropouts; weight them highest.
    score -= (underruns.min(10) as i32) * 5;
    // Overruns indicate capture backlog skipping.
    score -= (overruns.min(10) as i32) * 2;
    // Retransmits reflect Wi-Fi packet loss recovered by RTP resend.
    score -= (retransmits.min(15) as i32) * 2;
    // Excess adaptive jitter beyond target latency degrades responsiveness.
    let excess_jitter = jitter_ms.saturating_sub(target_latency_ms.max(100));
    if excess_jitter > 50 {
        score -= ((excess_jitter - 50) / 25).min(20) as i32;
    }
    score.clamp(0, 100) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_peaks_rms_and_clipping() {
        let block = [0.5f32, -1.0, 0.5, 0.0, f32::NAN, 0.25];
        let level = analyze_stereo_block(&block);
        assert!((level.peak_l - 0.5).abs() < 1e-5);
        assert!((level.peak_r - 1.0).abs() < 1e-5);
        assert!(level.clipped);
        assert!(level.rms_l > 0.0 && level.rms_l <= 0.5);
    }

    #[test]
    fn atomic_meter_roundtrips_without_loss() {
        let meter = AtomicStereoMeter::new();
        meter.store(StereoLevel {
            peak_l: 0.42,
            peak_r: 0.996,
            rms_l: 0.2,
            rms_r: 0.4,
            clipped: true,
        });
        let (l, r, clipped) = meter.load();
        assert!((l - 0.42).abs() < 0.002);
        assert!((r - 0.996).abs() < 0.002);
        assert!(clipped);
        meter.reset();
        assert_eq!(meter.load(), (0.0, 0.0, false));
    }

    #[test]
    fn stream_health_score_penalizes_degradation_and_clamps() {
        assert_eq!(compute_stream_health_score(0, 0, 0, 200, 250), 100);
        let degraded = compute_stream_health_score(2, 3, 5, 450, 250);
        assert!(degraded < 80);
        assert_eq!(compute_stream_health_score(999, 999, 999, 5000, 150), 0);
    }
}
