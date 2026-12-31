//! Sleep timer with smooth cosine fade-out for bedtime listening.
//!
//! When armed, audio streams at full gain until the final fade-out window
//! (default 30 seconds), then smoothly tapers to silence and signals the
//! streaming pipeline to disconnect cleanly.

use std::time::{Duration, Instant};

/// Default smooth fade-out window before disconnect.
pub const DEFAULT_FADE_OUT_SECS: u64 = 30;

/// Result of polling the sleep timer on each audio packet tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SleepTick {
    /// Sleep timer is not armed.
    Inactive,
    /// Sleep timer is active; multiply audio by `gain` (`0.0..=1.0`).
    Active { gain: f32, remaining_secs: u64 },
    /// Sleep timer reached zero and the pipeline should disconnect cleanly.
    Expired,
}

#[derive(Debug, Clone, Default)]
pub struct SleepTimer {
    deadline: Option<Instant>,
    fade_out: Duration,
}

impl SleepTimer {
    pub fn new() -> Self {
        Self {
            deadline: None,
            fade_out: Duration::from_secs(DEFAULT_FADE_OUT_SECS),
        }
    }

    /// Arms the sleep timer for `minutes` (0 cancels the timer).
    pub fn arm_minutes(&mut self, minutes: u32) {
        if minutes == 0 {
            self.cancel();
            return;
        }
        let duration = Duration::from_secs(u64::from(minutes).saturating_mul(60));
        self.arm_duration(duration, Duration::from_secs(DEFAULT_FADE_OUT_SECS));
    }

    /// Arms the sleep timer for an explicit duration and fade-out window.
    pub fn arm_duration(&mut self, duration: Duration, fade_out: Duration) {
        if duration.is_zero() {
            self.cancel();
            return;
        }
        let now = Instant::now();
        self.deadline = Some(now + duration);
        self.fade_out = fade_out.min(duration);
    }

    pub fn cancel(&mut self) {
        self.deadline = None;
    }

    pub fn is_active(&self) -> bool {
        self.deadline.is_some()
    }

    /// Polls the timer at the current instant.
    pub fn poll(&mut self) -> SleepTick {
        self.poll_at(Instant::now())
    }

    /// Deterministic time-based poll helper used by both runtime and unit tests.
    pub fn poll_at(&mut self, now: Instant) -> SleepTick {
        let Some(deadline) = self.deadline else {
            return SleepTick::Inactive;
        };
        if now >= deadline {
            self.deadline = None;
            return SleepTick::Expired;
        }
        let remaining = deadline.saturating_duration_since(now);
        let remaining_secs = remaining.as_secs().saturating_add(u64::from(
            remaining.subsec_nanos() > 0 && remaining.as_secs() == 0,
        ));
        let gain = if self.fade_out.is_zero() || remaining >= self.fade_out {
            1.0
        } else {
            let ratio = (remaining.as_secs_f32() / self.fade_out.as_secs_f32()).clamp(0.0, 1.0);
            // Smooth raised-cosine curve: 1.0 -> 0.0 with zero derivative at endpoints.
            0.5 * (1.0 - (std::f32::consts::PI * ratio).cos())
        };
        SleepTick::Active {
            gain,
            remaining_secs,
        }
    }
}

/// Applies a scalar fade gain to an interleaved stereo buffer in place.
pub fn apply_fade_gain(interleaved_stereo: &mut [f32], gain: f32) {
    if !gain.is_finite() {
        interleaved_stereo.fill(0.0);
        return;
    }
    let g = gain.clamp(0.0, 1.0);
    if (g - 1.0).abs() < 1e-6 {
        return;
    }
    for sample in interleaved_stereo.iter_mut() {
        *sample = if sample.is_finite() { *sample * g } else { 0.0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_smoothly_and_expires() {
        let mut timer = SleepTimer::new();
        let start = Instant::now();
        timer.deadline = Some(start + Duration::from_secs(60));
        timer.fade_out = Duration::from_secs(30);

        match timer.poll_at(start + Duration::from_secs(10)) {
            SleepTick::Active {
                gain,
                remaining_secs,
            } => {
                assert!((gain - 1.0).abs() < 1e-6);
                assert_eq!(remaining_secs, 50);
            }
            other => panic!("expected full-gain active tick, got {other:?}"),
        }

        match timer.poll_at(start + Duration::from_secs(45)) {
            SleepTick::Active {
                gain,
                remaining_secs,
            } => {
                assert!((gain - 0.5).abs() < 1e-3);
                assert_eq!(remaining_secs, 15);
            }
            other => panic!("expected mid-fade active tick, got {other:?}"),
        }

        assert_eq!(
            timer.poll_at(start + Duration::from_secs(60)),
            SleepTick::Expired
        );
        assert!(!timer.is_active());
    }

    #[test]
    fn arm_zero_cancels_timer_and_apply_fade_scales_samples() {
        let mut timer = SleepTimer::new();
        timer.arm_minutes(15);
        assert!(timer.is_active());
        timer.arm_minutes(0);
        assert!(!timer.is_active());

        let mut buf = [0.5f32, -0.5, f32::NAN, 1.0];
        apply_fade_gain(&mut buf, 0.5);
        assert!((buf[0] - 0.25).abs() < 1e-6);
        assert!((buf[1] + 0.25).abs() < 1e-6);
        assert_eq!(buf[2], 0.0);
        assert!((buf[3] - 0.5).abs() < 1e-6);
    }
}
