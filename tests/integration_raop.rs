use homepod_for_windows::config::{AudioMode, CodecPreference};
use homepod_for_windows::pipeline::{ConnectionState, StreamingPipeline};
use homepod_for_windows::protocol::discovery::{DiscoveredDevice, ProtocolCapability};
use homepod_for_windows::protocol::raop::{RaopError, RaopSession};
use homepod_for_windows::protocol::rtp::RTP_PAYLOAD_AUDIO;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

struct MockReceiver {
    port: u16,
    received_audio_packets: Arc<AtomicUsize>,
    saw_teardown: Arc<AtomicBool>,
    saw_volume: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl MockReceiver {
    fn start(reject_with_403: bool, send_malformed: bool) -> Self {
        let tcp_listener = TcpListener::bind("127.0.0.1:0").expect("bind mock tcp");
        let port = tcp_listener.local_addr().unwrap().port();
        tcp_listener.set_nonblocking(true).unwrap();

        let audio_udp = UdpSocket::bind("127.0.0.1:0").expect("bind mock audio udp");
        let audio_port = audio_udp.local_addr().unwrap().port();
        audio_udp.set_nonblocking(true).unwrap();

        let ctrl_udp = UdpSocket::bind("127.0.0.1:0").expect("bind mock ctrl udp");
        let ctrl_port = ctrl_udp.local_addr().unwrap().port();
        ctrl_udp.set_nonblocking(true).unwrap();

        let received_audio_packets = Arc::new(AtomicUsize::new(0));
        let saw_teardown = Arc::new(AtomicBool::new(false));
        let saw_volume = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));

        let recv_count = Arc::clone(&received_audio_packets);
        let stop_udp = Arc::clone(&stop);
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while !stop_udp.load(Ordering::Relaxed) {
                match audio_udp.recv_from(&mut buf) {
                    Ok((len, _)) if len >= 12 && (buf[1] & 0x7F) == RTP_PAYLOAD_AUDIO => {
                        recv_count.fetch_add(1, Ordering::Relaxed);
                    }
                    _ => thread::sleep(Duration::from_millis(2)),
                }
            }
        });

        let saw_td = Arc::clone(&saw_teardown);
        let saw_vol = Arc::clone(&saw_volume);
        let stop_tcp = Arc::clone(&stop);
        thread::spawn(move || {
            while !stop_tcp.load(Ordering::Relaxed) {
                match tcp_listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                        if send_malformed {
                            let _ = stream.write_all(b"GARBAGE_NOT_RTSP\r\n\r\n");
                            continue;
                        }
                        let mut reader = BufReader::new(stream.try_clone().unwrap());
                        loop {
                            let mut req_line = String::new();
                            if reader.read_line(&mut req_line).unwrap_or(0) == 0 {
                                break;
                            }
                            let method = req_line.split_whitespace().next().unwrap_or("");
                            let mut cseq = "1".to_string();
                            let mut content_len = 0usize;
                            loop {
                                let mut hdr = String::new();
                                if reader.read_line(&mut hdr).unwrap_or(0) == 0 {
                                    break;
                                }
                                let trimmed = hdr.trim();
                                if trimmed.is_empty() {
                                    break;
                                }
                                if let Some((k, v)) = trimmed.split_once(':') {
                                    if k.eq_ignore_ascii_case("cseq") {
                                        cseq = v.trim().to_string();
                                    } else if k.eq_ignore_ascii_case("content-length") {
                                        content_len = v.trim().parse().unwrap_or(0);
                                    }
                                }
                            }
                            if content_len > 0 {
                                let mut body = vec![0u8; content_len];
                                let _ = reader.read_exact(&mut body);
                                if String::from_utf8_lossy(&body).contains("volume:") {
                                    saw_vol.store(true, Ordering::Relaxed);
                                }
                            }

                            if reject_with_403 && method == "ANNOUNCE" {
                                let resp =
                                    format!("RTSP/1.0 403 Forbidden\r\nCSeq: {cseq}\r\n\r\n");
                                let _ = stream.write_all(resp.as_bytes());
                                break;
                            }

                            let resp = match method {
                                "SETUP" => format!(
                                    "RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\nSession: MOCK123\r\nTransport: RTP/AVP/UDP;unicast;mode=record;server_port={audio_port};control_port={ctrl_port};timing_port={ctrl_port}\r\n\r\n"
                                ),
                                "TEARDOWN" => {
                                    saw_td.store(true, Ordering::Relaxed);
                                    format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\n\r\n")
                                }
                                _ => format!("RTSP/1.0 200 OK\r\nCSeq: {cseq}\r\n\r\n"),
                            };
                            if stream.write_all(resp.as_bytes()).is_err() {
                                break;
                            }
                            if method == "TEARDOWN" {
                                break;
                            }
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        Self {
            port,
            received_audio_packets,
            saw_teardown,
            saw_volume,
            stop,
        }
    }
}

impl Drop for MockReceiver {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[test]
fn simulated_raop_session_streams_audio_volume_and_teardown() {
    let mock = MockReceiver::start(false, false);

    let mut session = RaopSession::connect(
        "127.0.0.1",
        mock.port,
        44_100,
        CodecPreference::Alac,
        250,
        -10.0,
    )
    .expect("connect to mock receiver");

    for _ in 0..10 {
        session
            .send_audio_frame(&[0xAA, 0xBB, 0xCC, 0xDD])
            .expect("send audio frame");
    }
    session.set_volume_db(-5.0).expect("set volume");
    session.flush().expect("flush");
    session.teardown();

    thread::sleep(Duration::from_millis(50));
    assert!(mock.received_audio_packets.load(Ordering::Relaxed) >= 5);
    assert!(mock.saw_volume.load(Ordering::Relaxed));
    assert!(mock.saw_teardown.load(Ordering::Relaxed));
}

#[test]
fn simulated_airplay2_403_returns_honest_auth_error() {
    let mock = MockReceiver::start(true, false);
    let err = RaopSession::connect(
        "127.0.0.1",
        mock.port,
        44_100,
        CodecPreference::Alac,
        250,
        -10.0,
    )
    .err()
    .expect("expected 403 auth error");

    assert!(matches!(
        err,
        RaopError::AuthOrAirPlay2Required { status: 403, .. }
    ));
}

#[test]
fn simulated_malformed_rtsp_response_does_not_panic() {
    let mock = MockReceiver::start(false, true);
    let res = RaopSession::connect(
        "127.0.0.1",
        mock.port,
        44_100,
        CodecPreference::PcmL16,
        250,
        -10.0,
    );
    assert!(res.is_err());
}

#[test]
fn simulated_pipeline_lifecycle_with_test_tone() {
    let mock = MockReceiver::start(false, false);
    let dev = DiscoveredDevice {
        id: "mock:1".into(),
        name: "Mock RAOP Speaker".into(),
        model: "MockReceiver".into(),
        host: "127.0.0.1".into(),
        port: mock.port,
        requires_password: false,
        capability: ProtocolCapability::RaopCompatible,
        is_manual: true,
    };

    let mut pipeline = StreamingPipeline::new();
    pipeline.start(
        dev,
        44_100,
        CodecPreference::Alac,
        200,
        0.75,
        false,
        AudioMode::LocalAndStream,
        false,
    );

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if matches!(pipeline.state(), ConnectionState::Streaming { .. }) {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert!(matches!(
        pipeline.state(),
        ConnectionState::Streaming { .. }
    ));

    pipeline.play_test_tone();
    for step in 0..5 {
        pipeline.set_volume(0.5 + step as f32 * 0.05, false);
    }
    thread::sleep(Duration::from_millis(120));
    let stats = pipeline.stats();
    assert!(stats.packets_sent > 0);
    assert!(stats.jitter_ms >= 100);

    pipeline.stop();
    assert_eq!(pipeline.state(), ConnectionState::Disconnected);
    assert!(mock.saw_teardown.load(Ordering::Relaxed));
    assert!(mock.saw_volume.load(Ordering::Relaxed));
}

#[test]
fn simulated_probe_and_sleep_timer_auto_disconnect() {
    use homepod_for_windows::protocol::probe::{probe_speaker, ProbeStatus};

    let mock_ok = MockReceiver::start(false, false);
    assert!(matches!(
        probe_speaker("127.0.0.1", mock_ok.port, Duration::from_secs(1)),
        ProbeStatus::RaopReady { .. }
    ));

    let dev = DiscoveredDevice {
        id: "mock:sleep".into(),
        name: "Sleep Timer Speaker".into(),
        model: "MockReceiver".into(),
        host: "127.0.0.1".into(),
        port: mock_ok.port,
        requires_password: false,
        capability: ProtocolCapability::RaopCompatible,
        is_manual: true,
    };

    let mut pipeline = StreamingPipeline::new();
    pipeline.start(
        dev,
        44_100,
        CodecPreference::Alac,
        200,
        0.7,
        false,
        AudioMode::LocalAndStream,
        false,
    );

    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if matches!(pipeline.state(), ConnectionState::Streaming { .. }) {
            break;
        }
        thread::sleep(Duration::from_millis(15));
    }
    assert!(matches!(
        pipeline.state(),
        ConnectionState::Streaming { .. }
    ));

    pipeline.play_test_tone();
    pipeline.set_sleep_timer_duration(Some(Duration::from_millis(180)), Duration::from_millis(90));
    thread::sleep(Duration::from_millis(60));
    let mid_stats = pipeline.stats();
    assert!(mid_stats.health_score > 0);
    assert!(mid_stats.sleep_remaining_secs.is_some());

    let stop_deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < stop_deadline {
        if pipeline.state() == ConnectionState::Disconnected {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(pipeline.state(), ConnectionState::Disconnected);
    assert!(mock_ok.saw_teardown.load(Ordering::Relaxed));
}
