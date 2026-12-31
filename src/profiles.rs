//! Per-app and per-speaker smart audio profiles + auto-connect trigger rules.

use crate::audio::dsp::EQ_BAND_COUNT;
use serde::{Deserialize, Serialize};

/// Reusable audio profile combining EQ, DRC ("Night Mode"), stereo widening, and latency.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioProfile {
    pub name: String,
    pub latency_ms: u32,
    pub eq_enabled: bool,
    pub eq_gains_db: [f32; EQ_BAND_COUNT],
    pub night_mode_drc: bool,
    pub stereo_widener: bool,
    pub stereo_width: f32,
}

impl AudioProfile {
    /// "Flat / Studio" transparent preset with DSP disabled for bit-faithful playback.
    pub fn flat_studio() -> Self {
        Self {
            name: "Flat / Studio".into(),
            latency_ms: 1000,
            eq_enabled: false,
            eq_gains_db: [0.0; EQ_BAND_COUNT],
            night_mode_drc: false,
            stereo_widener: false,
            stereo_width: 1.0,
        }
    }

    /// "Bass Boost" preset suited for compact speakers such as HomePod mini.
    pub fn bass_boost() -> Self {
        Self {
            name: "Bass Boost".into(),
            latency_ms: 1000,
            eq_enabled: true,
            eq_gains_db: [5.0, 3.0, 0.0, 0.5, 1.0],
            night_mode_drc: false,
            stereo_widener: false,
            stereo_width: 1.0,
        }
    }

    /// "Low Latency + Voice Clarity" preset suited for browser video and podcasts.
    pub fn low_latency_voice() -> Self {
        Self {
            name: "Low Latency + Voice Clarity".into(),
            latency_ms: 150,
            eq_enabled: true,
            eq_gains_db: [-2.0, 0.0, 3.0, 4.0, 1.0],
            night_mode_drc: true,
            stereo_widener: false,
            stereo_width: 1.0,
        }
    }

    /// "Movie Night" preset with dynamic loudness normalization enabled.
    pub fn movie_night() -> Self {
        Self {
            name: "Movie Night".into(),
            latency_ms: 350,
            eq_enabled: true,
            eq_gains_db: [2.0, 0.0, 1.5, 2.5, 1.0],
            night_mode_drc: true,
            stereo_widener: true,
            stereo_width: 1.25,
        }
    }

    /// Returns all built-in 1-click smart audio presets in UI display order.
    pub fn presets() -> [Self; 4] {
        [
            Self::flat_studio(),
            Self::bass_boost(),
            Self::low_latency_voice(),
            Self::movie_night(),
        ]
    }
}

/// Auto-connect rule matching a launched application name (case-insensitive substring).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoConnectRule {
    pub app_pattern: String,
    pub target_speaker_host: String,
    pub profile_name: Option<String>,
    pub enabled: bool,
}

impl AutoConnectRule {
    pub fn matches_process(&self, process_name: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let pat = self.app_pattern.trim().to_ascii_lowercase();
        if pat.is_empty() {
            return false;
        }
        process_name.to_ascii_lowercase().contains(&pat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_profiles_have_expected_settings() {
        let all = AudioProfile::presets();
        assert_eq!(all.len(), 4);
        assert!(!all[0].eq_enabled);

        let bass = AudioProfile::bass_boost();
        assert!(bass.eq_enabled);
        assert!(bass.eq_gains_db[0] > 0.0);

        let voice = AudioProfile::low_latency_voice();
        assert_eq!(voice.latency_ms, 150);
        assert!(voice.night_mode_drc);

        let movie = AudioProfile::movie_night();
        assert!(movie.night_mode_drc);
        assert!(movie.stereo_widener);
    }

    #[test]
    fn auto_connect_rule_matches_case_insensitively() {
        let rule = AutoConnectRule {
            app_pattern: "Spotify".into(),
            target_speaker_host: "192.168.1.42".into(),
            profile_name: Some("Bass Boost".into()),
            enabled: true,
        };
        assert!(rule.matches_process("spotify.exe"));
        assert!(rule.matches_process("Spotify"));
        assert!(!rule.matches_process("discord.exe"));
    }
}
