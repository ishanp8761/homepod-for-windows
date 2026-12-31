//! Lightweight DACP (Digital Audio Control Protocol) request parser.
//!
//! Translates incoming HomePod remote-control HTTP requests (`/ctrl-int/1/...`)
//! into [`MediaKeyAction`] values so physical taps on HomePod (`+`, `-`, play/pause)
//! control Windows media playback and volume.

use crate::platform::media::MediaKeyAction;

/// Parses a DACP command path (e.g. `"/ctrl-int/1/playpause"`) into a [`MediaKeyAction`].
pub fn parse_dacp_command(path: &str) -> Option<MediaKeyAction> {
    let base = path
        .split('?')
        .next()
        .unwrap_or(path)
        .trim()
        .trim_end_matches('/');
    let lower = base.to_ascii_lowercase();
    match lower.as_str() {
        "/ctrl-int/1/playpause" | "/ctrl-int/1/pause" | "/ctrl-int/1/play" => {
            Some(MediaKeyAction::PlayPause)
        }
        "/ctrl-int/1/nextitem" => Some(MediaKeyAction::NextTrack),
        "/ctrl-int/1/previtem" => Some(MediaKeyAction::PrevTrack),
        "/ctrl-int/1/volumeup" => Some(MediaKeyAction::VolumeUp),
        "/ctrl-int/1/volumedown" => Some(MediaKeyAction::VolumeDown),
        "/ctrl-int/1/mutetoggle" => Some(MediaKeyAction::VolumeMute),
        _ => None,
    }
}

/// Builds a minimal HTTP 204 No Content response for handled DACP commands.
pub fn dacp_no_content_response() -> &'static str {
    "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_dacp_commands() {
        assert_eq!(
            parse_dacp_command("/ctrl-int/1/playpause"),
            Some(MediaKeyAction::PlayPause)
        );
        assert_eq!(
            parse_dacp_command("/ctrl-int/1/nextitem?session-id=1"),
            Some(MediaKeyAction::NextTrack)
        );
        assert_eq!(
            parse_dacp_command("/CTRL-INT/1/VolumeUp/"),
            Some(MediaKeyAction::VolumeUp)
        );
        assert_eq!(
            parse_dacp_command("/ctrl-int/1/mutetoggle/?session-id=42"),
            Some(MediaKeyAction::VolumeMute)
        );
        assert_eq!(parse_dacp_command("/ctrl-int/1/unknown"), None);
    }
}
