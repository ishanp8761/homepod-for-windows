//! Media metadata representation and DMAP/DAAP payload encoding for RTSP `SET_PARAMETER`.
//!
//! Used by Windows SMTC and Linux MPRIS integrations to forward active track
//! title, artist, album, and optional JPEG cover art to AirPlay/RAOP receivers.

/// Active media track metadata reported by the operating system.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MediaMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork_jpeg: Option<Vec<u8>>,
}

impl MediaMetadata {
    pub fn is_empty(&self) -> bool {
        self.title.trim().is_empty()
            && self.artist.trim().is_empty()
            && self.album.trim().is_empty()
    }
}

const MAX_DMAP_FIELD_BYTES: usize = 1024;

fn push_dmap_str(buf: &mut Vec<u8>, tag: &[u8; 4], value: &str) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }
    let clean: String = trimmed.chars().filter(|&c| c != '\0').collect();
    if clean.is_empty() {
        return;
    }
    let mut end = clean.len().min(MAX_DMAP_FIELD_BYTES);
    while end > 0 && !clean.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &clean.as_bytes()[..end];
    buf.extend_from_slice(tag);
    buf.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    buf.extend_from_slice(bytes);
}

/// Encodes track metadata into a `mlit` DMAP/DAAP payload suitable for
/// `Content-Type: application/x-dmap-tagged`.
pub fn build_dmap_metadata_payload(meta: &MediaMetadata) -> Vec<u8> {
    let mut inner = Vec::with_capacity(128);
    push_dmap_str(&mut inner, b"minm", &meta.title);
    push_dmap_str(&mut inner, b"asar", &meta.artist);
    push_dmap_str(&mut inner, b"asal", &meta.album);

    let mut out = Vec::with_capacity(8 + inner.len());
    out.extend_from_slice(b"mlit");
    out.extend_from_slice(&(inner.len() as u32).to_be_bytes());
    out.extend_from_slice(&inner);
    out
}

/// Global media key actions mapped to AirPlay/DACP remote control commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKeyAction {
    VolumeUp,
    VolumeDown,
    VolumeMute,
    PlayPause,
    NextTrack,
    PrevTrack,
}

impl MediaKeyAction {
    pub fn dacp_command(self) -> Option<&'static str> {
        match self {
            Self::PlayPause => Some("playpause"),
            Self::NextTrack => Some("nextitem"),
            Self::PrevTrack => Some("previtem"),
            Self::VolumeUp | Self::VolumeDown | Self::VolumeMute => None,
        }
    }
}

/// Tracks synchronized Windows Core Audio endpoint volume and AirPlay hardware volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeSyncState {
    pub linear_volume: f32,
    pub muted: bool,
}

impl Default for VolumeSyncState {
    fn default() -> Self {
        Self {
            linear_volume: 0.75,
            muted: false,
        }
    }
}

impl VolumeSyncState {
    pub fn apply_key(&mut self, action: MediaKeyAction, step: f32) -> bool {
        let delta = if step.is_finite() && step > 0.0 {
            step.min(1.0)
        } else {
            0.05
        };
        let base = if self.linear_volume.is_finite() {
            self.linear_volume.clamp(0.0, 1.0)
        } else {
            0.75
        };
        match action {
            MediaKeyAction::VolumeUp => {
                self.linear_volume = (base + delta).clamp(0.0, 1.0);
                self.muted = false;
                true
            }
            MediaKeyAction::VolumeDown => {
                self.linear_volume = (base - delta).clamp(0.0, 1.0);
                true
            }
            MediaKeyAction::VolumeMute => {
                self.muted = !self.muted;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_dmap_mlit_with_track_fields() {
        let meta = MediaMetadata {
            title: "Midnight\0City".into(),
            artist: "M83".into(),
            album: "Hurry Up, We're Dreaming".into(),
            artwork_jpeg: None,
        };
        let payload = build_dmap_metadata_payload(&meta);
        assert_eq!(&payload[..4], b"mlit");
        let len = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]) as usize;
        assert_eq!(payload.len(), 8 + len);
        assert!(payload.windows(4).any(|w| w == b"minm"));
        assert!(payload.windows(4).any(|w| w == b"asar"));
        assert!(payload.windows(4).any(|w| w == b"asal"));
        assert!(!payload.windows(13).any(|w| w == b"Midnight\0City"));
    }

    #[test]
    fn empty_metadata_produces_empty_mlit_container() {
        let meta = MediaMetadata::default();
        assert!(meta.is_empty());
        assert_eq!(
            build_dmap_metadata_payload(&meta),
            b"mlit\x00\x00\x00\x00".to_vec()
        );
    }

    #[test]
    fn maps_media_keys_to_dacp_commands() {
        assert_eq!(MediaKeyAction::PlayPause.dacp_command(), Some("playpause"));
        assert_eq!(MediaKeyAction::NextTrack.dacp_command(), Some("nextitem"));
        assert_eq!(MediaKeyAction::PrevTrack.dacp_command(), Some("previtem"));
        assert_eq!(MediaKeyAction::VolumeMute.dacp_command(), None);
    }

    #[test]
    fn volume_sync_recovers_from_nan_volume() {
        let mut state = VolumeSyncState {
            linear_volume: f32::NAN,
            muted: true,
        };
        assert!(state.apply_key(MediaKeyAction::VolumeUp, 0.1));
        assert!((state.linear_volume - 0.85).abs() < 1e-5);
        assert!(!state.muted);
    }
}
// Metadata updates are rate-limited by callers to avoid RTSP chatter.
