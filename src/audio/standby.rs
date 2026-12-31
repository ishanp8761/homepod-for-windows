//! Smart auto-standby silence detector.
//!
//! Tracks RMS audio energy on the streaming thread with zero allocations.
//! After a configurable period of near-zero audio (default 30 seconds), signals
//! the session coordinator to cleanly release the HomePod until audio returns.

use std::time::Duration;

pub const DEFAULT_SILENCE_THRESHOLD_RMS: f32 = 1e-4;
pub const DEFAULT_STANDBY_TIMEOUT_SECS: u64 = 30;

/// Transition event emitted by [`SilenceDetector::feed_samples`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandbyTransition {
    None,
    EnterStandby,
    ResumeAudio,
}

/// Zero-allocation RMS silence detector for auto-standby.
#[derive(Debug, Clone)]
pub struct SilenceDetector {
    threshold_rms: f32,
    timeout_samples: u64,
    silent_samples: u64,
    in_standby: bool,
}

impl Default for SilenceDetector {
    fn default() -> Self {
        Self::new(
            DEFAULT_SILENCE_THRESHOLD_RMS,
            Duration::from_secs(DEFAULT_STANDBY_TIMEOUT_SECS),
            44_100,
        )
    }
}

impl SilenceDetector {
    pub fn new(threshold_rms: f32, timeout: Duration, sample_rate: u32) -> Self {
        let sr = sample_rate.max(1) as u64;
        let timeout_samples = timeout
            .as_secs()
            .saturating_mul(sr)
            .saturating_add((timeout.subsec_millis() as u64).saturating_mul(sr) / 1000)
            .max(1);
        Self {
            threshold_rms: if threshold_rms.is_finite() && threshold_rms >= 0.0 {
                threshold_rms
            } else {
                DEFAULT_SILENCE_THRESHOLD_RMS
            },
            timeout_samples,
            silent_samples: 0,
            in_standby: false,
        }
    }

    pub fn is_in_standby(&self) -> bool {
        self.in_standby
    }

    pub fn reset(&mut self) {
        self.silent_samples = 0;
        self.in_standby = false;
    }

    /// Evaluates a chunk of interleaved stereo `f32` samples and returns any standby transition.
    pub fn feed_interleaved_stereo(&mut self, samples: &[f32]) -> StandbyTransition {
        if samples.is_empty() {
            return StandbyTransition::None;
        }
        let mut sum_sq = 0.0_f64;
        let mut finite_count = 0usize;
        for &s in samples {
            if s.is_finite() {
                let v = s as f64;
                sum_sq += v * v;
                finite_count += 1;
            }
        }
        let rms = if finite_count > 0 {
            (sum_sq / finite_count as f64).sqrt() as f32
        } else {
            0.0
        };
        let frames = (samples.len() / 2) as u64;

        if rms >= self.threshold_rms {
            self.silent_samples = 0;
            if self.in_standby {
                self.in_standby = false;
                return StandbyTransition::ResumeAudio;
            }
            return StandbyTransition::None;
        }

        if self.in_standby {
            return StandbyTransition::None;
        }

        self.silent_samples = self.silent_samples.saturating_add(frames);
        if self.silent_samples >= self.timeout_samples {
            self.in_standby = true;
            return StandbyTransition::EnterStandby;
        }
        StandbyTransition::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enters_standby_after_timeout_and_resumes_on_audio() {
        let mut det = SilenceDetector::new(0.01, Duration::from_secs(1), 100);
        let silence = vec![0.0_f32; 100]; // 50 stereo frames
        assert_eq!(
            det.feed_interleaved_stereo(&silence),
            StandbyTransition::None
        );
        assert_eq!(
            det.feed_interleaved_stereo(&silence),
            StandbyTransition::EnterStandby
        );
        assert!(det.is_in_standby());

        let loud = vec![0.5_f32; 4];
        assert_eq!(
            det.feed_interleaved_stereo(&loud),
            StandbyTransition::ResumeAudio
        );
        assert!(!det.is_in_standby());
    }

    #[test]
    fn ignores_nan_samples_when_measuring_rms() {
        let mut det = SilenceDetector::new(0.01, Duration::from_secs(1), 100);
        let mixed = [f32::NAN, 0.5, 0.5, 0.5];
        assert_eq!(det.feed_interleaved_stereo(&mixed), StandbyTransition::None);
        assert_eq!(det.silent_samples, 0);
    }
}
