use chrono::Local;
use regex::Regex;
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};

const MAX_LOG_LINES: usize = 500;

static LOG_BUFFER: OnceLock<Mutex<VecDeque<String>>> = OnceLock::new();

fn buffer() -> &'static Mutex<VecDeque<String>> {
    LOG_BUFFER.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_LOG_LINES)))
}

pub fn record_event(level: &str, message: impl AsRef<str>) {
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    let line = format!("[{ts}] [{level}] {}", message.as_ref());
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
        .map(|g| g.iter().cloned().collect())
        .unwrap_or_default()
}

pub fn export_redacted_logs() -> String {
    let lines = recent_lines();
    let joined = lines.join("\n");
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
            r"(?i)(authorization|rsaaeskey|aesiv|x-apple-hkp|password|pin)\s*[:=]\s*[^\s,;]+",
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
        Regex::new(r"(?i)\b(?:[0-9a-f]{1,4}:){2,7}[0-9a-f]{0,4}\b").expect("valid ipv6 regex")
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
                      rsaaeskey:secretBase64Value Authorization: Basic abc123";
        let redacted = redact_sensitive_text(sample);
        assert!(!redacted.contains("192.168.1.55"));
        assert!(!redacted.contains("fe80::1a2b"));
        assert!(!redacted.contains("AA:BB:CC:DD:EE:FF"));
        assert!(!redacted.contains("A1B2C3D4E5F6"));
        assert!(!redacted.contains("secretBase64Value"));
        assert!(!redacted.contains("abc123"));
        assert!(redacted.contains("[REDACTED_IPV4]"));
        assert!(redacted.contains("[REDACTED_DEVICE_ID]"));
        assert!(redacted.contains("[REDACTED_SECRET]"));
    }
}
