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

fn push_dmap_str(buf: &mut Vec<u8>, tag: &[u8; 4], value: &str) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }
    let bytes = trimmed.as_bytes();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_dmap_mlit_with_track_fields() {
        let meta = MediaMetadata {
            title: "Midnight City".into(),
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
}
// Metadata updates are rate-limited by callers to avoid RTSP chatter.
