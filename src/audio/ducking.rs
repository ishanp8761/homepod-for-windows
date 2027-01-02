//! Smart Voice Ducking controller.
//!
//! Smoothly lowers streaming music volume when voice-call applications (e.g. Zoom,
//! Microsoft Teams, Discord) are active, then restores full volume when they go quiet.
//! Zero heap allocations on the audio thread.

pub const DEFAULT_DUCK_GAIN: f32 = 0.25;
pub const DEFAULT_DUCK_APPS: &[&str] = &["zoom", "teams", "discord", "slack", "meet"];

/// Smooth gain-ramp controller for smart voice ducking.
#[derive(Debug, Clone, Copy)]
pub struct VoiceDucking {
    enabled: bool,
    duck_gain: f32,
    current_gain: f32,
    target_gain: f32,
    smoothing: f32,
}

impl Default for VoiceDucking {
    fn default() -> Self {
        Self {
            enabled: false,
            duck_gain: DEFAULT_DUCK_GAIN,
            current_gain: 1.0,
            target_gain: 1.0,
            smoothing: 0.995,
        }
    }
}

impl VoiceDucking {
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.target_gain = 1.0;
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_duck_gain(&mut self, gain: f32) {
        if gain.is_finite() {
            self.duck_gain = gain.clamp(0.05, 1.0);
        }
    }

    /// Updates target gain based on whether a voice app is currently active.
    pub fn set_voice_active(&mut self, active: bool) {
        self.target_gain = if self.enabled && active {
            self.duck_gain
        } else {
            1.0
        };
    }

    pub fn current_gain(&self) -> f32 {
        self.current_gain
    }

    /// Returns true if a running process name matches a known voice/call app without allocating.
    pub fn is_voice_app(process_name: &str) -> bool {
        let bytes = process_name.as_bytes();
        DEFAULT_DUCK_APPS.iter().any(|app| {
            let needle = app.as_bytes();
            bytes.len() >= needle.len()
                && bytes
                    .windows(needle.len())
                    .any(|w| w.eq_ignore_ascii_case(needle))
        })
    }

    /// Applies smoothed ducking gain in-place to interleaved stereo samples.
    #[inline]
    pub fn process_interleaved_stereo(&mut self, samples: &mut [f32]) {
        if (self.target_gain - 1.0).abs() < 1e-6 && (self.current_gain - 1.0).abs() < 1e-4 {
            self.current_gain = 1.0;
            return;
        }
        let s = self.smoothing;
        let one_minus_s = 1.0 - s;
        let t = self.target_gain;
        for frame in samples.chunks_exact_mut(2) {
            self.current_gain = self.current_gain * s + t * one_minus_s;
            frame[0] *= self.current_gain;
            frame[1] *= self.current_gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_common_voice_apps() {
        assert!(VoiceDucking::is_voice_app("Discord.exe"));
        assert!(VoiceDucking::is_voice_app("Zoom"));
        assert!(VoiceDucking::is_voice_app("ms-teams.exe"));
        assert!(!VoiceDucking::is_voice_app("Spotify.exe"));
    }

    #[test]
    fn smoothly_lowers_and_restores_gain() {
        let mut d = VoiceDucking::default();
        d.set_enabled(true);
        d.set_voice_active(true);
        let mut buf = vec![1.0_f32; 2000];
        d.process_interleaved_stereo(&mut buf);
        assert!(d.current_gain() < 0.5);

        d.set_voice_active(false);
        d.process_interleaved_stereo(&mut buf);
        assert!(d.current_gain() > 0.5);
    }
}
