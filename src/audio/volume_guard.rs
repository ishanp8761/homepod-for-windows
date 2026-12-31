//! Safe Max Volume Ceiling guard to prevent accidental full-volume blasts.
//!
//! Clamps outgoing linear speaker volume (from UI sliders, quick +/- buttons,
//! or per-speaker recall) against a user-configured safety ceiling.

/// Lowest configurable max volume cap (10%).
pub const MIN_SAFE_VOLUME_CAP: f32 = 0.10;

/// Highest configurable max volume cap (100%, uncapped).
pub const MAX_SAFE_VOLUME_CAP: f32 = 1.0;

/// Sanitizes a configured max volume ceiling into `0.10..=1.0`.
pub fn sanitize_volume_cap(cap: f32) -> f32 {
    if !cap.is_finite() {
        return MAX_SAFE_VOLUME_CAP;
    }
    cap.clamp(MIN_SAFE_VOLUME_CAP, MAX_SAFE_VOLUME_CAP)
}

/// Clamps a requested linear volume (`0.0..=1.0`) to the active safe ceiling.
pub fn clamp_volume_to_cap(volume: f32, max_cap: f32) -> f32 {
    let cap = sanitize_volume_cap(max_cap);
    if !volume.is_finite() {
        return 0.0;
    }
    volume.clamp(0.0, cap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_non_finite_and_out_of_range_caps() {
        assert_eq!(sanitize_volume_cap(f32::NAN), MAX_SAFE_VOLUME_CAP);
        assert_eq!(sanitize_volume_cap(0.0), MIN_SAFE_VOLUME_CAP);
        assert_eq!(sanitize_volume_cap(2.5), MAX_SAFE_VOLUME_CAP);
        assert!((sanitize_volume_cap(0.65) - 0.65).abs() < 1e-6);
    }

    #[test]
    fn clamps_requested_volume_safely() {
        assert!((clamp_volume_to_cap(0.95, 0.70) - 0.70).abs() < 1e-6);
        assert!((clamp_volume_to_cap(0.45, 0.70) - 0.45).abs() < 1e-6);
        assert_eq!(clamp_volume_to_cap(f32::INFINITY, 0.70), 0.0);
        assert_eq!(clamp_volume_to_cap(-0.2, 0.70), 0.0);
    }
}
