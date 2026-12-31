use crate::audio::encoder::AudioEncoder;
use crate::audio::RAOP_FRAMES_PER_PACKET;
use crate::config::CodecPreference;
use crate::protocol::rtp::{
    build_audio_packet, build_resend_response, build_sync_packet, build_timing_response,
    current_ntp_timestamp, parse_resend_request, parse_timing_request, RetransmitBuffer,
};
use crate::protocol::rtsp::{parse_transport_port, read_response, send_request, RtspError};
use rand::Rng;
use std::io::BufReader;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RaopError {
    #[error("could not resolve target address {0}")]
    ResolveFailed(String),
    #[error("network I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("RTSP protocol error: {0}")]
    Rtsp(#[from] RtspError),
    #[error(
        "receiver rejected RAOP handshake with HTTP/RTSP {status} ({reason}). \
         Modern HomePod / AirPlay 2 devices often require HAP/FairPlay authentication \
         which is not supported in this MIT-licensed RAOP v1.5.0 release."
    )]
    AuthOrAirPlay2Required { status: u16, reason: String },
    #[error("receiver returned RTSP error {status}: {reason}")]
    ServerRejected { status: u16, reason: String },
    #[error("receiver SETUP response missing server_port in Transport header")]
    MissingServerPort,
}

pub struct RaopSession {
    tcp_stream: TcpStream,
    tcp_reader: BufReader<TcpStream>,
    remote_ip: IpAddr,
    rtsp_uri: String,
    session_id: String,
    cseq: u32,
    audio_sock: UdpSocket,
    control_sock: UdpSocket,
    timing_sock: UdpSocket,
    server_audio_addr: SocketAddr,
    server_control_addr: Option<SocketAddr>,
    ssrc: u32,
    seq: u16,
    rtp_timestamp: u32,
    first_audio_packet: bool,
    first_sync_packet: bool,
    last_sync_sent: Instant,
    latency_frames: u32,
    retransmit: RetransmitBuffer,
    retransmits_sent: u64,
    rtp_scratch: Vec<u8>,
    resend_scratch: Vec<u8>,
}

impl RaopSession {
    pub fn connect(
        host: &str,
        port: u16,
        sample_rate: u32,
        codec: CodecPreference,
        latency_ms: u32,
        initial_volume_db: f32,
    ) -> Result<Self, RaopError> {
        let addr_str = format_socket_addr(host, port);
        let mut candidates: Vec<SocketAddr> = addr_str.to_socket_addrs()?.take(4).collect();
        if candidates.is_empty() {
            return Err(RaopError::ResolveFailed(addr_str));
        }
        // Prefer IPv4 first on dual-stack LANs while falling back cleanly to IPv6.
        candidates.sort_by_key(|a| if a.is_ipv4() { 0u8 } else { 1u8 });

        let mut last_err = None;
        let mut connected = None;
        for addr in candidates {
            match TcpStream::connect_timeout(&addr, Duration::from_secs(5)) {
                Ok(stream) => {
                    connected = Some((addr, stream));
                    break;
                }
                Err(err) => last_err = Some(err),
            }
        }
        let (remote_addr, tcp_stream) = match connected {
            Some(pair) => pair,
            None => {
                return Err(match last_err {
                    Some(err) => RaopError::Io(err),
                    None => RaopError::ResolveFailed(addr_str),
                });
            }
        };
        let _ = tcp_stream.set_nodelay(true);
        tcp_stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        tcp_stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let local_ip = tcp_stream.local_addr()?.ip();

        let mut rng = rand::thread_rng();
        let session_num: u32 = rng.gen_range(100_000..u32::MAX);
        let ssrc: u32 = rng.gen();
        let seq: u16 = rng.gen();
        let rtp_timestamp: u32 = rng.gen();
        let rtsp_uri = format_rtsp_uri(local_ip, session_num);

        let bind_ip = match local_ip {
            IpAddr::V4(_) => "0.0.0.0:0",
            IpAddr::V6(_) => "[::]:0",
        };
        let audio_sock = UdpSocket::bind(bind_ip)?;
        let control_sock = UdpSocket::bind(bind_ip)?;
        let timing_sock = UdpSocket::bind(bind_ip)?;
        let _ = audio_sock.set_write_timeout(Some(Duration::from_millis(200)));
        let _ = control_sock.set_write_timeout(Some(Duration::from_millis(200)));
        control_sock.set_nonblocking(true)?;
        timing_sock.set_nonblocking(true)?;

        let local_control_port = control_sock.local_addr()?.port();
        let local_timing_port = timing_sock.local_addr()?.port();

        let mut cseq = 1u32;
        let dacp_id = format!("{:016X}", rng.gen::<u64>());
        let active_remote = format!("{}", rng.gen_range(100_000_000u32..u32::MAX));
        let client_instance = format!("{:016X}", rng.gen::<u64>());

        let mut reader = BufReader::new(tcp_stream.try_clone()?);

        send_request(
            &mut &tcp_stream,
            "OPTIONS",
            "*",
            cseq,
            &[
                ("Client-Instance", &client_instance),
                ("DACP-ID", &dacp_id),
                ("Active-Remote", &active_remote),
            ],
            None,
        )?;
        let opt_resp = read_response(&mut reader)?;
        check_rtsp_status(&opt_resp.status_code, &opt_resp.reason)?;
        cseq += 1;

        let ip_ver = match local_ip {
            IpAddr::V4(_) => "IP4",
            IpAddr::V6(_) => "IP6",
        };
        let sdp = format!(
            "v=0\r\n\
             o=iTunes {session_num} 0 IN {ip_ver} {local_ip}\r\n\
             s=HomePod for Windows\r\n\
             c=IN {ip_ver} {remote_ip}\r\n\
             t=0 0\r\n\
             m=audio 0 RTP/AVP 96\r\n\
             {codec_lines}",
            remote_ip = remote_addr.ip(),
            codec_lines = AudioEncoder::sdp_codec_lines_for(codec, sample_rate)
        );

        send_request(
            &mut &tcp_stream,
            "ANNOUNCE",
            &rtsp_uri,
            cseq,
            &[
                ("Content-Type", "application/sdp"),
                ("Client-Instance", &client_instance),
                ("DACP-ID", &dacp_id),
                ("Active-Remote", &active_remote),
            ],
            Some(sdp.as_bytes()),
        )?;
        let ann_resp = read_response(&mut reader)?;
        check_rtsp_status(&ann_resp.status_code, &ann_resp.reason)?;
        cseq += 1;

        let transport_hdr = format!(
            "RTP/AVP/UDP;unicast;interleaved=0-1;mode=record;control_port={local_control_port};timing_port={local_timing_port}"
        );
        send_request(
            &mut &tcp_stream,
            "SETUP",
            &rtsp_uri,
            cseq,
            &[
                ("Transport", &transport_hdr),
                ("Client-Instance", &client_instance),
                ("DACP-ID", &dacp_id),
                ("Active-Remote", &active_remote),
            ],
            None,
        )?;
        let setup_resp = read_response(&mut reader)?;
        check_rtsp_status(&setup_resp.status_code, &setup_resp.reason)?;
        cseq += 1;

        let transport_reply = setup_resp
            .header("transport")
            .ok_or(RaopError::MissingServerPort)?;
        let server_port = parse_transport_port(transport_reply, "server_port")
            .ok_or(RaopError::MissingServerPort)?;
        let server_control_port = parse_transport_port(transport_reply, "control_port");
        let session_id = setup_resp
            .header("session")
            .unwrap_or("1")
            .split(';')
            .next()
            .unwrap_or("1")
            .trim()
            .to_string();

        let rtp_info = format!("seq={seq};rtptime={rtp_timestamp}");
        send_request(
            &mut &tcp_stream,
            "RECORD",
            &rtsp_uri,
            cseq,
            &[
                ("Session", &session_id),
                ("Range", "npt=0-"),
                ("RTP-Info", &rtp_info),
            ],
            None,
        )?;
        let rec_resp = read_response(&mut reader)?;
        check_rtsp_status(&rec_resp.status_code, &rec_resp.reason)?;
        cseq += 1;

        let latency_frames = ((sample_rate as u64 * latency_ms as u64) / 1000) as u32;
        let mut session = Self {
            tcp_stream,
            tcp_reader: reader,
            remote_ip: remote_addr.ip(),
            rtsp_uri,
            session_id,
            cseq,
            audio_sock,
            control_sock,
            timing_sock,
            server_audio_addr: SocketAddr::new(remote_addr.ip(), server_port),
            server_control_addr: server_control_port.map(|p| SocketAddr::new(remote_addr.ip(), p)),
            ssrc,
            seq,
            rtp_timestamp,
            first_audio_packet: true,
            first_sync_packet: true,
            last_sync_sent: Instant::now()
                .checked_sub(Duration::from_secs(5))
                .unwrap_or_else(Instant::now),
            latency_frames,
            retransmit: RetransmitBuffer::new(256),
            retransmits_sent: 0,
            rtp_scratch: Vec::with_capacity(2048),
            resend_scratch: Vec::with_capacity(2048),
        };

        let _ = session.set_volume_db(initial_volume_db);
        Ok(session)
    }

    pub fn update_latency_ms(&mut self, sample_rate: u32, latency_ms: u32) {
        self.latency_frames = ((sample_rate as u64 * latency_ms as u64) / 1000) as u32;
    }

    pub fn retransmits_sent(&self) -> u64 {
        self.retransmits_sent
    }

    pub fn send_audio_frame(&mut self, encoded_payload: &[u8]) -> Result<(), RaopError> {
        if self.first_sync_packet || self.last_sync_sent.elapsed() >= Duration::from_secs(1) {
            if let Some(ctrl_addr) = self.server_control_addr {
                let sync = build_sync_packet(
                    self.rtp_timestamp,
                    self.latency_frames,
                    self.first_sync_packet,
                );
                let _ = self.control_sock.send_to(&sync, ctrl_addr);
            }
            self.first_sync_packet = false;
            self.last_sync_sent = Instant::now();
        }

        build_audio_packet(
            self.seq,
            self.rtp_timestamp,
            self.ssrc,
            self.first_audio_packet,
            encoded_payload,
            &mut self.rtp_scratch,
        );
        self.first_audio_packet = false;

        self.retransmit.store(self.seq, &self.rtp_scratch);
        self.audio_sock
            .send_to(&self.rtp_scratch, self.server_audio_addr)?;

        self.seq = self.seq.wrapping_add(1);
        self.rtp_timestamp = self
            .rtp_timestamp
            .wrapping_add(RAOP_FRAMES_PER_PACKET as u32);

        self.service_retransmit_requests();
        self.service_timing_requests();
        Ok(())
    }

    fn service_retransmit_requests(&mut self) {
        let mut buf = [0u8; 64];
        let mut sent = 0u32;
        const MAX_RESENDS_PER_FRAME: u32 = 16;
        for _ in 0..8 {
            if sent >= MAX_RESENDS_PER_FRAME {
                break;
            }
            match self.control_sock.recv_from(&mut buf) {
                Ok((len, src)) if src.ip() == self.remote_ip => {
                    if let Some((first_seq, count)) = parse_resend_request(&buf[..len]) {
                        for offset in 0..count {
                            if sent >= MAX_RESENDS_PER_FRAME {
                                break;
                            }
                            let target_seq = first_seq.wrapping_add(offset);
                            if let Some(orig) = self.retransmit.get(target_seq) {
                                build_resend_response(orig, &mut self.resend_scratch);
                                if self.control_sock.send_to(&self.resend_scratch, src).is_ok() {
                                    sent += 1;
                                    self.retransmits_sent = self.retransmits_sent.saturating_add(1);
                                }
                            }
                        }
                    }
                }
                _ => break,
            }
        }
    }

    fn service_timing_requests(&mut self) {
        let mut buf = [0u8; 64];
        for _ in 0..4 {
            match self.timing_sock.recv_from(&mut buf) {
                Ok((len, src)) if src.ip() == self.remote_ip => {
                    let recv_ntp = current_ntp_timestamp();
                    if let Some(ref_ntp) = parse_timing_request(&buf[..len]) {
                        let send_ntp = current_ntp_timestamp();
                        let resp = build_timing_response(ref_ntp, recv_ntp, send_ntp);
                        let _ = self.timing_sock.send_to(&resp, src);
                    }
                }
                _ => break,
            }
        }
    }

    pub fn set_volume_db(&mut self, db: f32) -> Result<(), RaopError> {
        let clamped = if db.is_finite() {
            db.clamp(-144.0, 0.0)
        } else {
            -144.0
        };
        let body = format!("volume: {clamped:.6}\r\n");
        let sent_cseq = self.cseq;
        send_request(
            &mut &self.tcp_stream,
            "SET_PARAMETER",
            &self.rtsp_uri,
            sent_cseq,
            &[
                ("Session", &self.session_id),
                ("Content-Type", "text/parameters"),
            ],
            Some(body.as_bytes()),
        )?;
        self.cseq = self.cseq.wrapping_add(1);
        let resp = read_response(&mut self.tcp_reader)?;
        warn_if_cseq_mismatch(&resp, sent_cseq);
        check_rtsp_status(&resp.status_code, &resp.reason)
    }

    pub fn flush(&mut self) -> Result<(), RaopError> {
        let rtp_info = format!("seq={};rtptime={}", self.seq, self.rtp_timestamp);
        let sent_cseq = self.cseq;
        send_request(
            &mut &self.tcp_stream,
            "FLUSH",
            &self.rtsp_uri,
            sent_cseq,
            &[("Session", &self.session_id), ("RTP-Info", &rtp_info)],
            None,
        )?;
        self.cseq = self.cseq.wrapping_add(1);
        self.first_audio_packet = true;
        self.retransmit.clear();
        let resp = read_response(&mut self.tcp_reader)?;
        warn_if_cseq_mismatch(&resp, sent_cseq);
        check_rtsp_status(&resp.status_code, &resp.reason)
    }

    pub fn teardown(mut self) {
        let _ = send_request(
            &mut &self.tcp_stream,
            "TEARDOWN",
            &self.rtsp_uri,
            self.cseq,
            &[("Session", &self.session_id)],
            None,
        );
        let _ = read_response(&mut self.tcp_reader);
    }
}

fn format_socket_addr(host: &str, port: u16) -> String {
    let trimmed = host.trim();
    if trimmed.contains(':') && !trimmed.starts_with('[') {
        format!("[{trimmed}]:{port}")
    } else {
        format!("{trimmed}:{port}")
    }
}

fn format_rtsp_uri(ip: IpAddr, session_num: u32) -> String {
    match ip {
        IpAddr::V4(v4) => format!("rtsp://{v4}/{session_num}"),
        IpAddr::V6(v6) => format!("rtsp://[{v6}]/{session_num}"),
    }
}

fn warn_if_cseq_mismatch(resp: &crate::protocol::rtsp::RtspResponse, expected: u32) {
    if let Some(raw) = resp.header("cseq") {
        if let Ok(got) = raw.parse::<u32>() {
            if got != expected {
                tracing::warn!("RTSP CSeq mismatch: expected {expected}, receiver replied {got}");
            }
        }
    }
}

fn check_rtsp_status(status: &u16, reason: &str) -> Result<(), RaopError> {
    match *status {
        200..=299 => Ok(()),
        401 | 403 | 470 => Err(RaopError::AuthOrAirPlay2Required {
            status: *status,
            reason: reason.to_string(),
        }),
        _ => Err(RaopError::ServerRejected {
            status: *status,
            reason: reason.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};

    #[test]
    fn formats_ipv4_and_ipv6_socket_addresses_and_rtsp_uris() {
        assert_eq!(
            format_socket_addr("192.168.1.50", 7000),
            "192.168.1.50:7000"
        );
        assert_eq!(format_socket_addr("::1", 7000), "[::1]:7000");
        assert_eq!(format_socket_addr("[fe80::1]", 5000), "[fe80::1]:5000");

        assert_eq!(
            format_rtsp_uri(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10)), 12345),
            "rtsp://192.168.1.10/12345"
        );
        assert_eq!(
            format_rtsp_uri(IpAddr::V6(Ipv6Addr::LOCALHOST), 12345),
            "rtsp://[::1]/12345"
        );
    }
}
