use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

pub const AIRPLAY_SERVICE_TYPE: &str = "_airplay._tcp.local.";
pub const RAOP_SERVICE_TYPE: &str = "_raop._tcp.local.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolCapability {
    RaopCompatible,
    AirPlay2AuthLikely,
    ManualUnknown,
}

impl ProtocolCapability {
    pub fn badge(self) -> &'static str {
        match self {
            Self::RaopCompatible => "RAOP / AirPlay 1",
            Self::AirPlay2AuthLikely => "AirPlay 2 (Auth likely required)",
            Self::ManualUnknown => "Manual target",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredDevice {
    pub id: String,
    pub name: String,
    pub model: String,
    pub host: String,
    pub port: u16,
    pub requires_password: bool,
    pub capability: ProtocolCapability,
    pub is_manual: bool,
}

pub fn parse_service_info(info: &ServiceInfo, is_raop: bool) -> Option<DiscoveredDevice> {
    let ip: IpAddr = info
        .get_addresses()
        .iter()
        .find(|addr| addr.is_ipv4())
        .or_else(|| info.get_addresses().iter().next())
        .copied()?;

    let full_name = info.get_fullname();
    let raw_instance = strip_mdns_service_suffix(full_name);

    let (raop_id, friendly_name) = if let Some((prefix, rest)) = raw_instance.split_once('@') {
        (Some(prefix.to_string()), rest.to_string())
    } else {
        (None, raw_instance.to_string())
    };

    let props = info.get_properties();
    let get_prop = |k: &str| -> Option<String> {
        props
            .get_property_val_str(k)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    let model = get_prop("am")
        .or_else(|| get_prop("model"))
        .unwrap_or_else(|| "Unknown AirPlay Device".to_string());
    let device_id = get_prop("deviceid")
        .or(raop_id)
        .unwrap_or_else(|| format!("{ip}:{}", info.get_port()));
    let requires_password = get_prop("pw")
        .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
        .unwrap_or(false);

    let port = info.get_port();
    if port == 0 {
        return None;
    }

    let features_raw = get_prop("ft").or_else(|| get_prop("features"));
    let capability = classify_capability(&model, features_raw.as_deref(), is_raop);

    Some(DiscoveredDevice {
        id: device_id,
        name: if friendly_name.is_empty() {
            ip.to_string()
        } else {
            friendly_name
        },
        model,
        host: ip.to_string(),
        port,
        requires_password,
        capability,
        is_manual: false,
    })
}

pub const MAX_DISCOVERED_DEVICES: usize = 128;

pub fn classify_capability(
    model: &str,
    features_hex: Option<&str>,
    is_raop_service: bool,
) -> ProtocolCapability {
    let lower_model = model.to_ascii_lowercase();
    if lower_model.contains("audioaccessory") || lower_model.contains("homepod") {
        return ProtocolCapability::AirPlay2AuthLikely;
    }

    if let Some(ft) = features_hex {
        if let Some((_lo, hi)) = ft.split_once(',') {
            let hi_clean = hi.trim_start_matches("0x").trim_start_matches("0X");
            if let Ok(hi_bits) = u64::from_str_radix(hi_clean, 16) {
                if (hi_bits & 0x14000) != 0 {
                    return ProtocolCapability::AirPlay2AuthLikely;
                }
            }
        }
    }

    if is_raop_service {
        ProtocolCapability::RaopCompatible
    } else {
        ProtocolCapability::AirPlay2AuthLikely
    }
}

pub fn manual_device(
    host: &str,
    port: u16,
    label: Option<&str>,
) -> Result<DiscoveredDevice, String> {
    let trimmed = host.trim();
    if trimmed.is_empty() {
        return Err("Please enter a speaker IP address (for example: 192.168.1.50).".into());
    }
    if port == 0 {
        return Err("Port must be between 1 and 65535.".into());
    }
    if trimmed.len() > 255 {
        return Err("Host name is too long (maximum 255 characters).".into());
    }
    if trimmed
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '/' | '\\' | '?' | '#' | '@'))
    {
        return Err("Host contains invalid characters.".into());
    }
    if (trimmed.contains('[') || trimmed.contains(']'))
        && !(trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() > 2)
    {
        return Err("IPv6 brackets in host must wrap a non-empty address (e.g. [fe80::1]).".into());
    }
    let name = label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(trimmed)
        .to_string();

    Ok(DiscoveredDevice {
        id: format!("manual:{trimmed}:{port}"),
        name,
        model: "Manual Entry".into(),
        host: trimmed.to_string(),
        port,
        requires_password: false,
        capability: ProtocolCapability::ManualUnknown,
        is_manual: true,
    })
}

pub struct DiscoveryManager {
    devices: Arc<Mutex<HashMap<String, DiscoveredDevice>>>,
    daemon: Option<ServiceDaemon>,
    workers: Vec<JoinHandle<()>>,
}

impl DiscoveryManager {
    pub fn start() -> Self {
        let devices = Arc::new(Mutex::new(HashMap::new()));
        let mut workers = Vec::new();

        let daemon = match ServiceDaemon::new() {
            Ok(d) => {
                for &(svc_type, is_raop) in
                    &[(RAOP_SERVICE_TYPE, true), (AIRPLAY_SERVICE_TYPE, false)]
                {
                    if let Ok(receiver) = d.browse(svc_type) {
                        let map = Arc::clone(&devices);
                        if let Ok(handle) = thread::Builder::new()
                            .name(format!("mdns-{}", if is_raop { "raop" } else { "airplay" }))
                            .spawn(move || {
                                while let Ok(event) = receiver.recv() {
                                    match event {
                                        ServiceEvent::ServiceResolved(info) => {
                                            if let Some(dev) = parse_service_info(&info, is_raop) {
                                                if let Ok(mut guard) = map.lock() {
                                                    let key = dev.host.clone();
                                                    let should_replace = match guard.get(&key) {
                                                        None => {
                                                            guard.len() < MAX_DISCOVERED_DEVICES
                                                        }
                                                        Some(_) => is_raop,
                                                    };
                                                    if should_replace {
                                                        guard.insert(key, dev);
                                                    }
                                                }
                                            }
                                        }
                                        ServiceEvent::ServiceRemoved(_, fullname) => {
                                            let instance = strip_mdns_service_suffix(&fullname);
                                            let removed_name = instance
                                                .split_once('@')
                                                .map(|(_, rest)| rest)
                                                .unwrap_or(instance);
                                            if !removed_name.is_empty() {
                                                if let Ok(mut guard) = map.lock() {
                                                    guard.retain(|_, d| d.name != removed_name);
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                            })
                        {
                            workers.push(handle);
                        }
                    }
                }
                Some(d)
            }
            Err(err) => {
                tracing::warn!("mDNS discovery daemon failed to start: {err}");
                None
            }
        };

        Self {
            devices,
            daemon,
            workers,
        }
    }

    pub fn snapshot(&self) -> Vec<DiscoveredDevice> {
        let mut list: Vec<DiscoveredDevice> = self
            .devices
            .lock()
            .map(|g| g.values().cloned().collect())
            .unwrap_or_default();
        list.sort_by(|a, b| cmp_ascii_case_insensitive(&a.name, &b.name));
        list
    }
}

fn cmp_ascii_case_insensitive(a: &str, b: &str) -> std::cmp::Ordering {
    for (ca, cb) in a.bytes().zip(b.bytes()) {
        let ord = ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase());
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

impl Drop for DiscoveryManager {
    fn drop(&mut self) {
        if let Some(daemon) = self.daemon.take() {
            let _ = daemon.shutdown();
        }
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

fn strip_mdns_service_suffix(full_name: &str) -> &str {
    let trimmed = full_name.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        return "AirPlay Speaker";
    }
    let lower = trimmed.to_ascii_lowercase();
    for suffix in ["._raop._tcp.local", "._airplay._tcp.local"] {
        if lower.ends_with(suffix) {
            let cut = trimmed.len() - suffix.len();
            let prefix = trimmed[..cut].trim();
            return if prefix.is_empty() {
                "AirPlay Speaker"
            } else {
                prefix
            };
        }
    }
    trimmed
        .split('.')
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("AirPlay Speaker")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_homepod_as_airplay2_auth_likely() {
        assert_eq!(
            classify_capability("AudioAccessory5,1", Some("0x4A7FFFF7,0x1E"), true),
            ProtocolCapability::AirPlay2AuthLikely
        );
        assert_eq!(
            classify_capability("homepod", None, true),
            ProtocolCapability::AirPlay2AuthLikely
        );
        assert_eq!(
            classify_capability("ShairportSync", Some("0x5A7FFFF7,0xE"), true),
            ProtocolCapability::RaopCompatible
        );
    }

    #[test]
    fn manual_device_rejects_bad_input() {
        assert!(manual_device("", 7000, None).is_err());
        assert!(manual_device("192.168.1.5\r\nEvil", 7000, None).is_err());
        assert!(manual_device(&"a".repeat(256), 7000, None).is_err());
        assert!(manual_device("192.168.1.5", 0, None).is_err());
        let ok = manual_device("192.168.1.5", 5000, Some("Desk Speaker")).unwrap();
        assert_eq!(ok.name, "Desk Speaker");
        assert_eq!(ok.port, 5000);
    }

    #[test]
    fn strip_mdns_suffix_preserves_dots_in_speaker_name() {
        assert_eq!(
            strip_mdns_service_suffix("AABBCCDDEEFF@Studio v2.0._raop._tcp.local."),
            "AABBCCDDEEFF@Studio v2.0"
        );
        assert_eq!(
            strip_mdns_service_suffix("Living Room.Mini._airplay._tcp.local."),
            "Living Room.Mini"
        );
        assert_eq!(
            strip_mdns_service_suffix("Kitchen._raop._tcp.local"),
            "Kitchen"
        );
        assert_eq!(strip_mdns_service_suffix(""), "AirPlay Speaker");
    }
}
