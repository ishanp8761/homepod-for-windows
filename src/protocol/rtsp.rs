use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use thiserror::Error;

const MAX_HEADER_LINES: usize = 64;
const MAX_LINE_LEN: usize = 4096;
const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Debug, Error)]
pub enum RtspError {
    #[error("I/O error on RTSP control connection: {0}")]
    Io(#[from] std::io::Error),
    #[error("malformed RTSP status line: {0}")]
    MalformedStatus(String),
    #[error("malformed RTSP header or limit exceeded")]
    MalformedHeaders,
    #[error("RTSP body exceeds safe size limit ({0} bytes)")]
    BodyTooLarge(usize),
    #[error("unexpected end of RTSP stream")]
    UnexpectedEof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RtspResponse {
    pub status_code: u16,
    pub reason: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl RtspResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .get(&name.to_ascii_lowercase())
            .map(String::as_str)
    }
}

fn push_sanitized(buf: &mut Vec<u8>, s: &str) {
    for b in s.bytes() {
        if !b.is_ascii_control() {
            buf.push(b);
        }
    }
}

pub fn send_request<W: Write>(
    stream: &mut W,
    method: &str,
    uri: &str,
    cseq: u32,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(), RtspError> {
    let mut buf = Vec::with_capacity(512);
    push_sanitized(&mut buf, method);
    buf.push(b' ');
    push_sanitized(&mut buf, uri);
    buf.extend_from_slice(b" RTSP/1.0\r\n");
    write!(buf, "CSeq: {cseq}\r\n")?;
    write!(
        buf,
        "User-Agent: HomePodForWindows/{}\r\n",
        env!("CARGO_PKG_VERSION")
    )?;
    for (k, v) in headers {
        push_sanitized(&mut buf, k);
        buf.extend_from_slice(b": ");
        push_sanitized(&mut buf, v);
        buf.extend_from_slice(b"\r\n");
    }
    if let Some(b) = body {
        write!(buf, "Content-Length: {}\r\n", b.len())?;
    }
    write!(buf, "\r\n")?;
    if let Some(b) = body {
        buf.extend_from_slice(b);
    }
    stream.write_all(&buf)?;
    stream.flush()?;
    Ok(())
}

pub fn read_response<R: Read>(reader: &mut BufReader<R>) -> Result<RtspResponse, RtspError> {
    let mut line_scratch = Vec::with_capacity(128);
    let status_line = read_bounded_line(reader, &mut line_scratch)?;
    if status_line.is_empty() {
        return Err(RtspError::UnexpectedEof);
    }

    let mut parts = status_line.splitn(3, ' ');
    let version = parts
        .next()
        .ok_or_else(|| RtspError::MalformedStatus(status_line.clone()))?;
    if !matches!(version, "RTSP/1.0" | "RTSP/1.1") {
        return Err(RtspError::MalformedStatus(status_line));
    }
    let code_str = parts
        .next()
        .ok_or_else(|| RtspError::MalformedStatus(status_line.clone()))?;
    let status_code: u16 = code_str
        .parse()
        .map_err(|_| RtspError::MalformedStatus(status_line.clone()))?;
    if !(100..=599).contains(&status_code) {
        return Err(RtspError::MalformedStatus(status_line));
    }
    let reason = parts.next().unwrap_or("").trim().to_string();

    let mut headers = HashMap::new();
    let mut terminated = false;
    for _ in 0..MAX_HEADER_LINES {
        let line = read_bounded_line(reader, &mut line_scratch)?;
        if line.is_empty() {
            terminated = true;
            break;
        }
        let (k, v) = line.split_once(':').ok_or(RtspError::MalformedHeaders)?;
        let key = k.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Err(RtspError::MalformedHeaders);
        }
        headers.insert(key, v.trim().to_string());
    }
    if !terminated {
        return Err(RtspError::MalformedHeaders);
    }

    let content_len: usize = match headers.get("content-length") {
        Some(v) => v
            .parse::<usize>()
            .map_err(|_| RtspError::MalformedHeaders)?,
        None => 0,
    };

    if content_len > MAX_BODY_BYTES {
        return Err(RtspError::BodyTooLarge(content_len));
    }

    let mut body = vec![0u8; content_len];
    if content_len > 0 {
        reader.read_exact(&mut body)?;
    }

    Ok(RtspResponse {
        status_code,
        reason,
        headers,
        body,
    })
}

fn read_bounded_line<R: Read>(
    reader: &mut BufReader<R>,
    raw: &mut Vec<u8>,
) -> Result<String, RtspError> {
    raw.clear();
    let mut total = 0usize;
    loop {
        let avail = reader.fill_buf()?;
        if avail.is_empty() {
            if raw.is_empty() {
                return Ok(String::new());
            }
            break;
        }
        if let Some(pos) = avail.iter().position(|&b| b == b'\n') {
            let take = pos + 1;
            total = total.saturating_add(take);
            if total > MAX_LINE_LEN {
                return Err(RtspError::MalformedHeaders);
            }
            raw.extend_from_slice(&avail[..take]);
            reader.consume(take);
            break;
        } else {
            let len = avail.len();
            total = total.saturating_add(len);
            if total > MAX_LINE_LEN {
                return Err(RtspError::MalformedHeaders);
            }
            raw.extend_from_slice(avail);
            reader.consume(len);
        }
    }
    while matches!(raw.last(), Some(b'\r' | b'\n')) {
        raw.pop();
    }
    Ok(String::from_utf8_lossy(raw).into_owned())
}

pub fn parse_transport_port(transport: &str, key: &str) -> Option<u16> {
    for part in transport.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.eq_ignore_ascii_case(key) {
                let first = v.split('-').next().unwrap_or(v).trim();
                return first.parse::<u16>().ok();
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn parses_valid_rtsp_response_and_transport() {
        let raw = b"RTSP/1.0 200 OK\r\nCSeq: 3\r\nTransport: RTP/AVP/UDP;unicast;mode=record;server_port=6000;control_port=6001;timing_port=6002\r\nSession: 123456\r\n\r\n";
        let mut reader = BufReader::new(Cursor::new(&raw[..]));
        let resp = read_response(&mut reader).expect("parse response");
        assert_eq!(resp.status_code, 200);
        assert_eq!(resp.header("session"), Some("123456"));
        let tr = resp.header("transport").unwrap();
        assert_eq!(parse_transport_port(tr, "server_port"), Some(6000));
        assert_eq!(parse_transport_port(tr, "control_port"), Some(6001));
        assert_eq!(parse_transport_port(tr, "timing_port"), Some(6002));
    }

    #[test]
    fn rejects_malformed_status_and_oversized_body() {
        let bad = b"HTTP/1.1 200 OK\r\n\r\n";
        let mut reader = BufReader::new(Cursor::new(&bad[..]));
        assert!(read_response(&mut reader).is_err());

        let bad_ver = b"RTSP/1.999 200 OK\r\n\r\n";
        let mut reader_ver = BufReader::new(Cursor::new(&bad_ver[..]));
        assert!(read_response(&mut reader_ver).is_err());

        let huge = b"RTSP/1.0 200 OK\r\nContent-Length: 99999999\r\n\r\n";
        let mut reader2 = BufReader::new(Cursor::new(&huge[..]));
        assert!(matches!(
            read_response(&mut reader2),
            Err(RtspError::BodyTooLarge(_))
        ));
    }

    #[test]
    fn send_request_strips_crlf_and_control_char_injection() {
        let mut out = Vec::new();
        send_request(
            &mut out,
            "OPTIONS\r\n\0BAD",
            "*\r\nInject: 1",
            1,
            &[("X-Test\r\nInjected", "ok\x00\r\nEvil: 1")],
            None,
        )
        .expect("send request");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.starts_with("OPTIONSBAD *Inject: 1 RTSP/1.0\r\n"));
        assert!(text.contains("X-TestInjected: okEvil: 1\r\n"));
        assert!(!text.contains('\0'));
        assert!(!text.contains("\r\nEvil:"));
    }

    #[test]
    fn rejects_invalid_content_length_empty_header_and_unterminated_headers() {
        let bad_len = b"RTSP/1.0 200 OK\r\nContent-Length: abc\r\n\r\n";
        let mut reader = BufReader::new(Cursor::new(&bad_len[..]));
        assert!(matches!(
            read_response(&mut reader),
            Err(RtspError::MalformedHeaders)
        ));

        let empty_key = b"RTSP/1.0 200 OK\r\n: stray\r\n\r\n";
        let mut reader_empty = BufReader::new(Cursor::new(&empty_key[..]));
        assert!(matches!(
            read_response(&mut reader_empty),
            Err(RtspError::MalformedHeaders)
        ));

        let mut many_headers = String::from("RTSP/1.0 200 OK\r\n");
        for i in 0..MAX_HEADER_LINES + 2 {
            many_headers.push_str(&format!("X-H-{i}: val\r\n"));
        }
        many_headers.push_str("\r\n");
        let mut reader2 = BufReader::new(Cursor::new(many_headers.into_bytes()));
        assert!(matches!(
            read_response(&mut reader2),
            Err(RtspError::MalformedHeaders)
        ));
    }
}
