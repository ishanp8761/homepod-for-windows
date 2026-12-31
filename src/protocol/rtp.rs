use std::time::{SystemTime, UNIX_EPOCH};

pub const RTP_PAYLOAD_AUDIO: u8 = 0x60;
pub const RTP_PAYLOAD_TIMING_REQ: u8 = 0x52;
pub const RTP_PAYLOAD_TIMING_RESP: u8 = 0x53;
pub const RTP_PAYLOAD_SYNC: u8 = 0x54;
pub const RTP_PAYLOAD_RESEND_REQ: u8 = 0x55;
pub const RTP_PAYLOAD_RESEND_RESP: u8 = 0x56;

const NTP_UNIX_EPOCH_DELTA: u64 = 2_208_988_800;

pub fn build_audio_packet(
    seq: u16,
    rtp_timestamp: u32,
    ssrc: u32,
    is_first_after_flush: bool,
    payload: &[u8],
    out: &mut Vec<u8>,
) {
    let pt = if is_first_after_flush {
        0x80 | RTP_PAYLOAD_AUDIO
    } else {
        RTP_PAYLOAD_AUDIO
    };
    out.clear();
    out.reserve(12 + payload.len());
    out.extend_from_slice(&[0x80, pt]);
    out.extend_from_slice(&seq.to_be_bytes());
    out.extend_from_slice(&rtp_timestamp.to_be_bytes());
    out.extend_from_slice(&ssrc.to_be_bytes());
    out.extend_from_slice(payload);
}

pub fn build_sync_packet(rtp_timestamp_now: u32, latency_frames: u32, is_first: bool) -> [u8; 20] {
    let mut pkt = [0u8; 20];
    pkt[0] = if is_first { 0x90 } else { 0x80 };
    pkt[1] = 0x80 | RTP_PAYLOAD_SYNC;
    pkt[2] = 0x00;
    pkt[3] = 0x07;

    let play_ts = rtp_timestamp_now.wrapping_sub(latency_frames);
    let (ntp_sec, ntp_frac) = current_ntp_timestamp();

    pkt[4..8].copy_from_slice(&play_ts.to_be_bytes());
    pkt[8..12].copy_from_slice(&ntp_sec.to_be_bytes());
    pkt[12..16].copy_from_slice(&ntp_frac.to_be_bytes());
    pkt[16..20].copy_from_slice(&rtp_timestamp_now.to_be_bytes());
    pkt
}

pub fn parse_timing_request(packet: &[u8]) -> Option<[u8; 8]> {
    if packet.len() < 32 {
        return None;
    }
    if (packet[0] & 0xC0) != 0x80 {
        return None;
    }
    if (packet[1] & 0x7F) != RTP_PAYLOAD_TIMING_REQ {
        return None;
    }
    let mut send_time = [0u8; 8];
    send_time.copy_from_slice(&packet[24..32]);
    Some(send_time)
}

pub fn build_timing_response(
    reference_ntp: [u8; 8],
    recv_ntp: (u32, u32),
    send_ntp: (u32, u32),
) -> [u8; 32] {
    let mut pkt = [0u8; 32];
    pkt[0] = 0x80;
    pkt[1] = 0x80 | RTP_PAYLOAD_TIMING_RESP;
    pkt[2] = 0x00;
    pkt[3] = 0x07;
    // Bytes 4..8 are reserved zero padding per RAOP timing packet format.
    pkt[8..16].copy_from_slice(&reference_ntp);
    pkt[16..20].copy_from_slice(&recv_ntp.0.to_be_bytes());
    pkt[20..24].copy_from_slice(&recv_ntp.1.to_be_bytes());
    pkt[24..28].copy_from_slice(&send_ntp.0.to_be_bytes());
    pkt[28..32].copy_from_slice(&send_ntp.1.to_be_bytes());
    pkt
}

pub fn parse_resend_request(packet: &[u8]) -> Option<(u16, u16)> {
    if packet.len() < 8 {
        return None;
    }
    if (packet[0] & 0xC0) != 0x80 {
        return None;
    }
    let pt = packet[1] & 0x7F;
    if pt != RTP_PAYLOAD_RESEND_REQ {
        return None;
    }
    let first_seq = u16::from_be_bytes([packet[4], packet[5]]);
    let count = u16::from_be_bytes([packet[6], packet[7]]);
    if count == 0 || count > 64 {
        return None;
    }
    Some((first_seq, count))
}

pub fn build_resend_response(original_audio_packet: &[u8], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(4 + original_audio_packet.len());
    out.extend_from_slice(&[0x80, 0x80 | RTP_PAYLOAD_RESEND_RESP, 0x00, 0x01]);
    out.extend_from_slice(original_audio_packet);
}

pub fn current_ntp_timestamp() -> (u32, u32) {
    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs().wrapping_add(NTP_UNIX_EPOCH_DELTA) as u32;
    let frac = (((dur.subsec_nanos() as u64) << 32) / 1_000_000_000) as u32;
    (secs, frac)
}

pub struct RetransmitBuffer {
    slots: Vec<Option<(u16, Vec<u8>)>>,
    mask: usize,
}

impl RetransmitBuffer {
    pub fn new(capacity_pow2: usize) -> Self {
        let cap = capacity_pow2.clamp(64, 4096).next_power_of_two();
        Self {
            slots: vec![None; cap],
            mask: cap - 1,
        }
    }

    pub fn store(&mut self, seq: u16, packet: &[u8]) {
        let idx = (seq as usize) & self.mask;
        match &mut self.slots[idx] {
            Some((stored_seq, buf)) => {
                *stored_seq = seq;
                buf.clear();
                if buf.capacity() < packet.len() {
                    buf.reserve(packet.len() - buf.capacity());
                }
                buf.extend_from_slice(packet);
            }
            slot => *slot = Some((seq, packet.to_vec())),
        }
    }

    pub fn get(&self, seq: u16) -> Option<&[u8]> {
        let idx = (seq as usize) & self.mask;
        match &self.slots[idx] {
            Some((stored_seq, data)) if *stored_seq == seq => Some(data.as_slice()),
            _ => None,
        }
    }

    pub fn clear(&mut self) {
        self.slots.fill(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_rtp_audio_and_sync_packets() {
        let mut out = Vec::new();
        build_audio_packet(42, 88_200, 0x1122_3344, true, &[1, 2, 3, 4], &mut out);
        assert_eq!(out.len(), 16);
        assert_eq!(out[0], 0x80);
        assert_eq!(out[1], 0xE0);
        assert_eq!(u16::from_be_bytes([out[2], out[3]]), 42);
        assert_eq!(u32::from_be_bytes([out[4], out[5], out[6], out[7]]), 88_200);
        assert_eq!(
            u32::from_be_bytes([out[8], out[9], out[10], out[11]]),
            0x1122_3344
        );

        let sync = build_sync_packet(100_000, 44_100, true);
        assert_eq!(sync[0], 0x90);
        assert_eq!(sync[1], 0xD4);
        assert_eq!(
            u32::from_be_bytes([sync[4], sync[5], sync[6], sync[7]]),
            55_900
        );
        assert_eq!(
            u32::from_be_bytes([sync[16], sync[17], sync[18], sync[19]]),
            100_000
        );
    }

    #[test]
    fn resend_request_parsing_and_history_buffer() {
        let req = [0x80, 0xD5, 0x00, 0x01, 0x00, 0x10, 0x00, 0x02];
        assert_eq!(parse_resend_request(&req), Some((16, 2)));
        let bad_req = [0x80, 0xD5, 0x00, 0x01, 0x00, 0x10, 0x01, 0x00];
        assert_eq!(parse_resend_request(&bad_req), None);

        let mut hist = RetransmitBuffer::new(128);
        hist.store(16, &[0xAA, 0xBB]);
        assert_eq!(hist.get(16), Some(&[0xAA, 0xBB][..]));
        assert_eq!(hist.get(17), None);
    }

    #[test]
    fn timing_request_and_response_roundtrip() {
        let mut req = [0u8; 32];
        req[0] = 0x80;
        req[1] = 0x80 | RTP_PAYLOAD_TIMING_REQ;
        let ref_ntp = [1, 2, 3, 4, 5, 6, 7, 8];
        req[24..32].copy_from_slice(&ref_ntp);

        let parsed = parse_timing_request(&req).expect("valid timing request");
        assert_eq!(parsed, ref_ntp);
        assert_eq!(parse_timing_request(&req[..16]), None);

        let resp = build_timing_response(parsed, (100, 200), (100, 250));
        assert_eq!(resp[0], 0x80);
        assert_eq!(resp[1], 0x80 | RTP_PAYLOAD_TIMING_RESP);
        assert_eq!(&resp[8..16], &ref_ntp);
        assert_eq!(
            u32::from_be_bytes([resp[16], resp[17], resp[18], resp[19]]),
            100
        );
        assert_eq!(
            u32::from_be_bytes([resp[28], resp[29], resp[30], resp[31]]),
            250
        );
    }
}
