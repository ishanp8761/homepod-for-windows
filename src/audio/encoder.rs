use crate::audio::{RAOP_FRAMES_PER_PACKET, STEREO_CHANNELS};
use crate::config::CodecPreference;
use alac_encoder::{AlacEncoder, FormatDescription};

pub struct AudioEncoder {
    codec: CodecPreference,
    input_desc: FormatDescription,
    alac: Option<AlacEncoder>,
    pcm_bytes_scratch: Vec<u8>,
    max_alac_size: usize,
}

impl AudioEncoder {
    pub fn new(codec: CodecPreference, sample_rate: u32) -> Self {
        let sr = sample_rate as f64;
        let input_desc = FormatDescription::pcm::<i16>(sr, STEREO_CHANNELS as u32);
        let (alac, pcm_bytes_scratch, max_alac_size) = match codec {
            CodecPreference::Alac => {
                let output_desc = FormatDescription::alac(
                    sr,
                    RAOP_FRAMES_PER_PACKET as u32,
                    STEREO_CHANNELS as u32,
                );
                let max_alac_size = output_desc.max_packet_size().max(4096);
                let alac = AlacEncoder::new(&output_desc);
                let scratch = Vec::with_capacity(
                    RAOP_FRAMES_PER_PACKET * STEREO_CHANNELS * std::mem::size_of::<i16>(),
                );
                (Some(alac), scratch, max_alac_size)
            }
            CodecPreference::PcmL16 => (None, Vec::new(), 0),
        };

        Self {
            codec,
            input_desc,
            alac,
            pcm_bytes_scratch,
            max_alac_size,
        }
    }

    pub fn encode_packet(&mut self, stereo_i16: &[i16], out: &mut Vec<u8>) -> usize {
        out.clear();
        match self.codec {
            CodecPreference::Alac => {
                self.pcm_bytes_scratch.clear();
                self.pcm_bytes_scratch.reserve(stereo_i16.len() * 2);
                for &sample in stereo_i16 {
                    self.pcm_bytes_scratch
                        .extend_from_slice(&sample.to_ne_bytes());
                }
                out.resize(self.max_alac_size, 0);
                let encoded_len = self
                    .alac
                    .as_mut()
                    .map(|enc| enc.encode(&self.input_desc, &self.pcm_bytes_scratch, out))
                    .unwrap_or(0);
                out.truncate(encoded_len);
                encoded_len
            }
            CodecPreference::PcmL16 => {
                out.reserve(stereo_i16.len() * 2);
                for &sample in stereo_i16 {
                    out.extend_from_slice(&sample.to_be_bytes());
                }
                out.len()
            }
        }
    }

    pub fn sdp_codec_lines_for(codec: CodecPreference, sample_rate: u32) -> String {
        match codec {
            CodecPreference::Alac => format!(
                "a=rtpmap:96 AppleLossless\r\n\
                 a=fmtp:96 {frames} 0 16 40 10 14 2 255 0 0 {sr}\r\n",
                frames = RAOP_FRAMES_PER_PACKET,
                sr = sample_rate
            ),
            CodecPreference::PcmL16 => format!("a=rtpmap:96 L16/{sr}/2\r\n", sr = sample_rate),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_alac_packet_non_empty() {
        let mut enc = AudioEncoder::new(CodecPreference::Alac, 44_100);
        let mut pcm = vec![0i16; RAOP_FRAMES_PER_PACKET * STEREO_CHANNELS];
        for i in 0..RAOP_FRAMES_PER_PACKET {
            let s = ((i as f32 * 0.1).sin() * 12000.0) as i16;
            pcm[i * 2] = s;
            pcm[i * 2 + 1] = s;
        }
        let mut out = Vec::new();
        let len = enc.encode_packet(&pcm, &mut out);
        assert!(len > 0);
        assert_eq!(out.len(), len);
    }

    #[test]
    fn encodes_pcm_l16_big_endian() {
        let mut enc = AudioEncoder::new(CodecPreference::PcmL16, 44_100);
        let pcm = vec![0x0102i16, -2i16];
        let mut out = Vec::new();
        let len = enc.encode_packet(&pcm, &mut out);
        assert_eq!(len, 4);
        assert_eq!(out, vec![0x01, 0x02, 0xFF, 0xFE]);
    }
}
