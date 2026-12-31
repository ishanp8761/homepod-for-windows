use regex::Regex;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_LINES: usize = 500;
const MAX_LOG_MSG_BYTES: usize = 1024;

static LOG_BUFFER: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn buffer() -> &'static Mutex<VecDeque<String>> {
    LOG_BUFFER.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_LOG_LINES)))
}

fn format_utc_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let hour = tod / 3_600;
    let min = (tod % 3_600) / 60;
    let sec = tod % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02} {hour:02}:{min:02}:{sec:02}Z")
}

fn sanitize_log_message(message: &str) -> String {
    let mut end = message.len().min(MAX_LOG_MSG_BYTES);
    while end > 0 && !message.is_char_boundary(end) {
        end -= 1;
    }
    let slice = &message[..end];
    let mut out = String::with_capacity(slice.len());
    for ch in slice.chars() {
        if matches!(ch, '\r' | '\n') {
            out.push(' ');
        } else if !ch.is_control() {
            out.push(ch);
        }
    }
    out
}

pub fn record_event(level: &str, message: impl AsRef<str>) {
    let ts = format_utc_timestamp();
    let clean = sanitize_log_message(message.as_ref());
    let line = format!("[{ts}] [{level}] {clean}");
    if let Ok(mut guard) = buffer().lock() {
        if guard.len() >= MAX_LOG_LINES {
            guard.pop_front();
        }
        guard.push_back(line);
    }
}

pub fn recent_lines() -> Vec<String> {
    buffer()
        .lock()
        .map(|g| {
            let mut out = Vec::with_capacity(g.len());
            out.extend(g.iter().cloned());
            out
        })
        .unwrap_or_default()
}

pub fn clear_logs() {
    if let Ok(mut guard) = buffer().lock() {
        guard.clear();
    }
}

pub fn export_redacted_logs() -> String {
    let joined = buffer()
        .lock()
        .map(|g| {
            let cap = g.iter().map(|s| s.len() + 1).sum();
            let mut out = String::with_capacity(cap);
            for (i, line) in g.iter().enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                out.push_str(line);
            }
            out
        })
        .unwrap_or_default();
    redact_sensitive_text(&joined)
}

pub fn redact_sensitive_text(input: &str) -> String {
    static RE_SECRET: OnceLock<Regex> = OnceLock::new();
    static RE_MAC: OnceLock<Regex> = OnceLock::new();
    static RE_IPV4: OnceLock<Regex> = OnceLock::new();
    static RE_IPV6: OnceLock<Regex> = OnceLock::new();
    static RE_RAOP_ID: OnceLock<Regex> = OnceLock::new();

    let re_secret = RE_SECRET.get_or_init(|| {
        Regex::new(
            r"(?i)(authorization|rsaaeskey|aesiv|x-apple-hkp|password|pin|token|secret|cookie)\s*[:=]\s*(?:(?:basic|bearer|digest)\s+)?[^\s,;]+",
        )
        .expect("valid secret regex")
    });
    let re_mac = RE_MAC.get_or_init(|| {
        Regex::new(r"(?i)\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b").expect("valid mac regex")
    });
    let re_ipv4 = RE_IPV4.get_or_init(|| {
        Regex::new(r"\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b")
            .expect("valid ipv4 regex")
    });
    let re_ipv6 = RE_IPV6.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:[0-9a-f]{1,4}:){7}[0-9a-f]{1,4}\b|\b(?:[0-9a-f]{1,4}:){1,6}:(?:[0-9a-f]{1,4}:){0,5}[0-9a-f]{1,4}\b|\b(?:[0-9a-f]{1,4}:){1,7}:|:(?::[0-9a-f]{1,4}){1,7}\b",
        )
        .expect("valid ipv6 regex")
    });
    let re_raop_id = RE_RAOP_ID
        .get_or_init(|| Regex::new(r"(?i)\b[0-9a-f]{12}@").expect("valid raop prefix regex"));

    let s = re_secret.replace_all(input, "$1=[REDACTED_SECRET]");
    let s = re_mac.replace_all(&s, "[REDACTED_DEVICE_ID]");
    let s = re_raop_id.replace_all(&s, "[REDACTED_DEVICE_ID]@");
    let s = re_ipv4.replace_all(&s, "[REDACTED_IPV4]");
    let s = re_ipv6.replace_all(&s, "[REDACTED_IPV6]");
    s.into_owned()
}

/// Compact runtime snapshot for generating a privacy-redacted support report.
#[derive(Debug, Clone)]
pub struct DiagnosticSummary<'a> {
    pub app_version: &'a str,
    pub codec: &'a str,
    pub sample_rate: u32,
    pub latency_ms: u32,
    pub health_score: u8,
    pub jitter_ms: u32,
    pub retransmits: u64,
    pub overruns: u64,
    pub underruns: u64,
    pub packets_sent: u64,
}

/// Formats a compact, privacy-redacted markdown troubleshooting bundle ready
/// to paste into a GitHub issue.
pub fn format_diagnostic_report(summary: &DiagnosticSummary<'_>) -> String {
    let logs = export_redacted_logs();
    let log_tail: Vec<&str> = logs
        .lines()
        .rev()
        .take(40)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let body = if log_tail.is_empty() {
        "(no events recorded)".to_string()
    } else {
        log_tail.join("\n")
    };
    let report = format!(
        "### HomePod for Windows Support Report\n\
         - **Version:** v{}\n\
         - **Platform:** {} / {}\n\
         - **Codec & Rate:** {} @ {} Hz\n\
         - **Latency Target:** {} ms (adaptive jitter: {} ms)\n\
         - **Stream Health:** {}/100 (packets: {}, retransmits: {}, overruns: {}, underruns: {})\n\n\
         #### Recent Redacted Events\n\
         ```text\n{}\n```\n",
        summary.app_version,
        std::env::consts::OS,
        std::env::consts::ARCH,
        summary.codec,
        summary.sample_rate,
        summary.latency_ms,
        summary.jitter_ms,
        summary.health_score,
        summary.packets_sent,
        summary.retransmits,
        summary.overruns,
        summary.underruns,
        body
    );
    redact_sensitive_text(&report)
}

pub fn init_tracing() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_ipv4_ipv6_mac_raop_and_secrets() {
        let sample = "Connected to 192.168.1.55 (fe80::1a2b:3c4d:5e6f:7890) \
                      deviceid=AA:BB:CC:DD:EE:FF service=A1B2C3D4E5F6@HomePod \
                      rsaaeskey:secretBase64Value Authorization: Basic abc123 token=tok_999";
        let redacted = redact_sensitive_text(sample);
        assert!(!redacted.contains("192.168.1.55"));
        assert!(!redacted.contains("fe80::1a2b"));
        assert!(!redacted.contains("AA:BB:CC:DD:EE:FF"));
        assert!(!redacted.contains("A1B2C3D4E5F6"));
        assert!(!redacted.contains("secretBase64Value"));
        assert!(!redacted.contains("abc123"));
        assert!(!redacted.contains("tok_999"));
        assert!(redacted.contains("[REDACTED_IPV4]"));
        assert!(redacted.contains("[REDACTED_DEVICE_ID]"));
        assert!(redacted.contains("[REDACTED_SECRET]"));
    }

    #[test]
    fn formats_utc_timestamp() {
        let ts = format_utc_timestamp();
        assert_eq!(ts.len(), 20);
        assert!(ts.ends_with('Z'));
    }

    #[test]
    fn preserves_utc_timestamps_while_redacting_ipv6_variants() {
        let line = "[2026-12-30 20:09:06Z] [INFO] Connecting to ::1 and 2001:db8::42";
        let redacted = redact_sensitive_text(line);
        assert!(redacted.contains("[2026-12-30 20:09:06Z]"));
        assert!(!redacted.contains("::1"));
        assert!(!redacted.contains("2001:db8::42"));
        assert_eq!(redacted.matches("[REDACTED_IPV6]").count(), 2);

        let full = "Peer 2001:0db8:85a3:0000:0000:8a2e:0370:7334 dropped";
        assert_eq!(redact_sensitive_text(full), "Peer [REDACTED_IPV6] dropped");
    }

    #[test]
    fn sanitizes_log_forging_newlines_and_truncates_oversized_messages() {
        let clean = sanitize_log_message("ok\r\n[FAKE] injected\x00");
        assert!(!clean.contains('\r'));
        assert!(!clean.contains('\n'));
        assert!(!clean.contains('\0'));
        let huge = "a".repeat(MAX_LOG_MSG_BYTES * 2);
        assert_eq!(sanitize_log_message(&huge).len(), MAX_LOG_MSG_BYTES);
    }

    #[test]
    fn diagnostic_report_includes_metrics_and_redacts_secrets() {
        record_event("INFO", "Connected to 192.168.1.99 token=supersecret123");
        let report = format_diagnostic_report(&DiagnosticSummary {
            app_version: "1.5.0",
            codec: "ALAC",
            sample_rate: 44_100,
            latency_ms: 350,
            health_score: 98,
            jitter_ms: 350,
            retransmits: 1,
            overruns: 0,
            underruns: 0,
            packets_sent: 1200,
        });
        assert!(report.contains("HomePod for Windows Support Report"));
        assert!(report.contains("98/100"));
        assert!(!report.contains("192.168.1.99"));
        assert!(!report.contains("supersecret123"));
    }
}
