//! Metadata specification for a future virtual Windows audio playback endpoint.
//!
//! Honest engineering note: Exposing each speaker as a native Windows 11
//! `IMMDevice` playback endpoint requires a signed kernel-mode / WDM/AVStream
//! virtual audio driver (WDK + EV certificate). This user-mode struct defines
//! the endpoint metadata interface without claiming a driver is bundled today.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualEndpointSpec {
    pub id: String,
    pub friendly_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

impl VirtualEndpointSpec {
    pub fn new(id: impl Into<String>, friendly_name: impl Into<String>, sample_rate: u32) -> Self {
        Self {
            id: id.into(),
            friendly_name: friendly_name.into(),
            sample_rate,
            channels: 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_spec_defaults_to_stereo() {
        let spec = VirtualEndpointSpec::new("hpfw:1", "Living Room", 44_100);
        assert_eq!(spec.channels, 2);
        assert_eq!(spec.sample_rate, 44_100);
    }
}
