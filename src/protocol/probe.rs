//! Fast non-destructive TCP + RTSP `OPTIONS` speaker reachability & latency probe.
//!
//! Lets users verify in under two seconds whether a speaker IP/port is reachable
//! on their LAN, measure round-trip latency, and distinguish RAOP-ready receivers
//! from AirPlay 2 authentication-gated speakers or firewall/VPN blocks.

use crate::protocol::discovery::manual_device;
use crate::protocol::rtsp::read_response;
use std::io::{BufReader, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

/// Structured result of probing a target AirPlay / RAOP speaker endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeStatus {
    /// Speaker accepted RTSP `OPTIONS` with 200 OK (RAOP/AirPlay responsive).
    RaopReady { rtt_ms: u32, server: Option<String> },
    /// Speaker responded with HTTP/RTSP 401/403 (AirPlay 2 / HomeKit auth required).
    AirPlay2AuthRequired { rtt_ms: u32, status: u16 },
    /// Speaker is reachable over TCP but returned another RTSP status code.
    ServerRejected { rtt_ms: u32, status: u16 },
    /// Host validation, DNS resolution, TCP connect, or RTSP read failed.
    Unreachable { reason: String },
}

impl ProbeStatus {
    pub fn summary(&self) -> String {
        match self {
            Self::RaopReady { rtt_ms, server } => {
                if let Some(srv) = server {
                    format!("Reachable ({rtt_ms} ms) — RAOP ready ({srv})")
                } else {
                    format!("Reachable ({rtt_ms} ms) — RAOP ready")
                }
            }
            Self::AirPlay2AuthRequired { rtt_ms, status } => {
                format!(
                    "Reachable ({rtt_ms} ms) — AirPlay 2 auth required (RTSP {status}). \
                     Set Home app 'Allow Speaker & TV Access' to 'Everyone'."
                )
            }
            Self::ServerRejected { rtt_ms, status } => {
                format!("Reachable ({rtt_ms} ms) — speaker returned RTSP {status}")
            }
            Self::Unreachable { reason } => format!("Unreachable — {reason}"),
        }
    }
}

/// Probes `host:port` with a bounded TCP connect and RTSP `OPTIONS *` request.
pub fn probe_speaker(host: &str, port: u16, timeout: Duration) -> ProbeStatus {
    let dev = match manual_device(host, port, None) {
        Ok(d) => d,
        Err(reason) => return ProbeStatus::Unreachable { reason },
    };

    let bounded_timeout = timeout.clamp(Duration::from_millis(100), Duration::from_secs(5));
    let mut addrs: Vec<SocketAddr> = match (dev.host.as_str(), dev.port).to_socket_addrs() {
        Ok(iter) => iter.collect(),
        Err(err) => {
            return ProbeStatus::Unreachable {
                reason: format!("could not resolve host: {err}"),
            };
        }
    };
    if addrs.is_empty() {
        return ProbeStatus::Unreachable {
            reason: "host resolved to no network addresses".into(),
        };
    }
    // Prefer IPv4 first on dual-stack LANs to avoid IPv6 link-local stalls.
    addrs.sort_by_key(|a| u8::from(a.is_ipv6()));

    let start = Instant::now();
    let mut connected: Option<TcpStream> = None;
    let mut last_err: Option<std::io::Error> = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, bounded_timeout) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(err) => last_err = Some(err),
        }
    }

    let mut stream = match connected {
        Some(s) => s,
        None => {
            return ProbeStatus::Unreachable {
                reason: last_err
                    .map(|e| format!("TCP connect failed ({e}) — check speaker IP, Wi-Fi subnet, VPN, or Firewall"))
                    .unwrap_or_else(|| "TCP connect failed".into()),
            };
        }
    };

    let _ = stream.set_read_timeout(Some(bounded_timeout));
    let _ = stream.set_write_timeout(Some(bounded_timeout));

    let req = format!(
        "OPTIONS * RTSP/1.0\r\nCSeq: 1\r\nUser-Agent: HomePodForWindows/{}\r\n\r\n",
        env!("CARGO_PKG_VERSION")
    );
    if let Err(err) = stream.write_all(req.as_bytes()) {
        return ProbeStatus::Unreachable {
            reason: format!("failed sending RTSP OPTIONS ({err})"),
        };
    }

    let mut reader = BufReader::new(stream);
    let resp = match read_response(&mut reader) {
        Ok(r) => r,
        Err(err) => {
            return ProbeStatus::Unreachable {
                reason: format!("invalid or timed-out RTSP reply ({err})"),
            };
        }
    };
    let rtt_ms = start.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;

    match resp.status_code {
        200 => ProbeStatus::RaopReady {
            rtt_ms,
            server: resp
                .header("server")
                .or_else(|| resp.header("public"))
                .map(|s| s.chars().take(64).collect()),
        },
        401 | 403 => ProbeStatus::AirPlay2AuthRequired {
            rtt_ms,
            status: resp.status_code,
        },
        other => ProbeStatus::ServerRejected {
            rtt_ms,
            status: other,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::thread;

    fn spawn_single_reply_server(reply: &'static [u8]) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind probe listener");
        let port = listener.local_addr().unwrap().port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(reply);
            }
        });
        port
    }

    #[test]
    fn probe_reports_raop_ready_on_200_ok() {
        let port = spawn_single_reply_server(
            b"RTSP/1.0 200 OK\r\nCSeq: 1\r\nServer: AirTunes/366.0\r\n\r\n",
        );
        let res = probe_speaker("127.0.0.1", port, Duration::from_secs(1));
        match res {
            ProbeStatus::RaopReady { server, .. } => {
                assert_eq!(server.as_deref(), Some("AirTunes/366.0"));
            }
            other => panic!("expected RaopReady, got {other:?}"),
        }
    }

    #[test]
    fn probe_reports_airplay2_auth_required_on_403() {
        let port = spawn_single_reply_server(b"RTSP/1.0 403 Forbidden\r\nCSeq: 1\r\n\r\n");
        let res = probe_speaker("127.0.0.1", port, Duration::from_secs(1));
        assert!(matches!(
            res,
            ProbeStatus::AirPlay2AuthRequired { status: 403, .. }
        ));
    }

    #[test]
    fn probe_rejects_invalid_host_or_port() {
        let res = probe_speaker("192.168.1.10", 0, Duration::from_secs(1));
        assert!(matches!(res, ProbeStatus::Unreachable { .. }));
    }
}
