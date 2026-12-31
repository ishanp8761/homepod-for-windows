//! Local-only IP and subnet classifier for VPN / split-tunneling diagnostics.
//!
//! Performs zero network calls: purely classifies user-entered speaker hosts so
//! the UI can surface clear guidance when a target IP lies outside the private
//! home LAN or uses a VPN / CGNAT range.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanClassification {
    /// Standard RFC 1918 (IPv4) or ULA (IPv6 `fc00::/7`) private home network.
    PrivateLan,
    /// Localhost loopback (`127.0.0.0/8` or `::1`).
    Loopback,
    /// Link-local address (`169.254.0.0/16` or `fe80::/10`).
    LinkLocal,
    /// Carrier-Grade NAT / VPN overlay range (`100.64.0.0/10`, e.g. Tailscale/CGNAT).
    CarrierGradeNat,
    /// Publicly routable IP address (usually unreachable for local AirPlay speakers).
    PublicOrRouted,
    /// Non-IP hostname (such as `homepod.local`).
    Hostname,
}

fn classify_ipv4(ip: Ipv4Addr) -> LanClassification {
    let octets = ip.octets();
    if ip.is_loopback() {
        LanClassification::Loopback
    } else if ip.is_private() {
        LanClassification::PrivateLan
    } else if ip.is_link_local() {
        LanClassification::LinkLocal
    } else if octets[0] == 100 && (octets[1] & 0b1100_0000) == 64 {
        LanClassification::CarrierGradeNat
    } else {
        LanClassification::PublicOrRouted
    }
}

fn classify_ipv6(ip: Ipv6Addr) -> LanClassification {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return classify_ipv4(v4);
    }
    let seg0 = ip.segments()[0];
    if ip.is_loopback() {
        LanClassification::Loopback
    } else if (seg0 & 0xfe00) == 0xfc00 {
        // Unique Local Address (fc00::/7)
        LanClassification::PrivateLan
    } else if (seg0 & 0xffc0) == 0xfe80 {
        // Link-Local (fe80::/10)
        LanClassification::LinkLocal
    } else {
        LanClassification::PublicOrRouted
    }
}

/// Classifies a user-supplied speaker host string without performing DNS lookups.
pub fn classify_host(host: &str) -> LanClassification {
    let trimmed = host.trim();
    let unbracketed = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    let without_zone = unbracketed.split('%').next().unwrap_or(unbracketed);

    match without_zone.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => classify_ipv4(v4),
        Ok(IpAddr::V6(v6)) => classify_ipv6(v6),
        Err(_) => LanClassification::Hostname,
    }
}

/// Returns a helpful troubleshooting hint if the target host looks non-LAN or VPN-routed.
pub fn vpn_hint_for_host(host: &str) -> Option<&'static str> {
    match classify_host(host) {
        LanClassification::PublicOrRouted => Some(
            "Warning: This looks like a public IP, not a private home LAN address. \
             AirPlay speakers normally use 192.168.x.x, 10.x.x.x, or 172.16-31.x.x.",
        ),
        LanClassification::CarrierGradeNat => Some(
            "Note: 100.64.x.x is a VPN / CGNAT address. If you use a VPN, enable local \
             LAN bypass (split tunneling) so AirPlay packets reach your speaker.",
        ),
        LanClassification::LinkLocal => Some(
            "Note: Link-local addresses (169.254.x.x / fe80::) require both devices to share \
             the same network interface without router hops.",
        ),
        LanClassification::Hostname if host.trim().to_ascii_lowercase().ends_with(".local") => {
            Some(
                "Tip: '.local' hostnames rely on mDNS (UDP 5353). If a VPN is active and blocks \
                 mDNS, enter the speaker's direct 192.168.x.x IP address instead.",
            )
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_ipv4_and_ipv6_ranges_accurately() {
        assert_eq!(classify_host("192.168.1.50"), LanClassification::PrivateLan);
        assert_eq!(classify_host("10.0.0.12"), LanClassification::PrivateLan);
        assert_eq!(classify_host("172.16.4.2"), LanClassification::PrivateLan);
        assert_eq!(classify_host("127.0.0.1"), LanClassification::Loopback);
        assert_eq!(classify_host("169.254.1.2"), LanClassification::LinkLocal);
        assert_eq!(
            classify_host("100.100.1.5"),
            LanClassification::CarrierGradeNat
        );
        assert_eq!(classify_host("8.8.8.8"), LanClassification::PublicOrRouted);
        assert_eq!(classify_host("[::1]"), LanClassification::Loopback);
        assert_eq!(classify_host("[fd00::1234]"), LanClassification::PrivateLan);
        assert_eq!(
            classify_host("[fe80::1%eth0]"),
            LanClassification::LinkLocal
        );
        assert_eq!(classify_host("homepod.local"), LanClassification::Hostname);
    }

    #[test]
    fn returns_vpn_hints_only_when_helpful() {
        assert!(vpn_hint_for_host("192.168.1.50").is_none());
        assert!(vpn_hint_for_host("8.8.8.8").is_some());
        assert!(vpn_hint_for_host("100.80.1.9").is_some());
        assert!(vpn_hint_for_host("living-room.local").is_some());
    }
}
