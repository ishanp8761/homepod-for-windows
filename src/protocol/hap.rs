//! HomeKit Accessory Protocol (HAP) transient pairing protocol primitives.
//!
//! Provides TLV8 encoding/decoding and pairing state definitions used for
//! AirPlay 2 / HomePod OS 14-18+ `/pair-setup` and `/pair-verify` flows.

use thiserror::Error;

/// Active transport encryption mode reported by the streaming pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EncryptionMode {
    #[default]
    PlainRaop,
    HapChaCha20Poly1305,
}

impl EncryptionMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::PlainRaop => "Plain RAOP (AirPlay 1)",
            Self::HapChaCha20Poly1305 => "HAP ChaCha20-Poly1305",
        }
    }
}

/// HAP transient pairing state machine phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HapPairingState {
    #[default]
    Unpaired,
    PairSetupM1Sent,
    PairSetupM3Sent,
    PairVerifyM1Sent,
    PairVerifyM3Sent,
    Paired,
}

/// Standard HAP TLV8 tag identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TlvType {
    Method = 0x00,
    Identifier = 0x01,
    Salt = 0x02,
    PublicKey = 0x03,
    Proof = 0x04,
    EncryptedData = 0x05,
    State = 0x06,
    Error = 0x07,
    Flags = 0x13,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlvItem {
    pub tag: u8,
    pub value: Vec<u8>,
}

pub const MAX_TLV8_BYTES: usize = 64 * 1024;
pub const MAX_TLV8_ITEMS: usize = 128;
pub const MAX_TLV8_VALUE_BYTES: usize = 16 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HapError {
    #[error("truncated TLV8 item header or value")]
    TruncatedTlv,
    #[error("TLV8 payload exceeds safe bounds")]
    LimitExceeded,
    #[error("pairing rejected by accessory with HAP error code {0}")]
    AccessoryRejected(u8),
}

/// Encodes TLV8 items, automatically splitting values longer than 255 bytes
/// into consecutive fragments sharing the same tag per the HAP specification.
pub fn encode_tlv8(items: &[TlvItem]) -> Vec<u8> {
    let cap: usize = items
        .iter()
        .map(|item| {
            if item.value.is_empty() {
                2
            } else {
                let chunks = item.value.len().div_ceil(255);
                item.value.len().saturating_add(chunks.saturating_mul(2))
            }
        })
        .sum();
    let mut out = Vec::with_capacity(cap);
    for item in items {
        if item.value.is_empty() {
            out.push(item.tag);
            out.push(0);
            continue;
        }
        for chunk in item.value.chunks(255) {
            out.push(item.tag);
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
    }
    out
}

/// Decodes TLV8 bytes, coalescing consecutive fragments with the same tag
/// while enforcing strict size and item-count limits.
pub fn decode_tlv8(input: &[u8]) -> Result<Vec<TlvItem>, HapError> {
    if input.len() > MAX_TLV8_BYTES {
        return Err(HapError::LimitExceeded);
    }
    let mut items: Vec<TlvItem> = Vec::new();
    let mut i = 0;
    while i < input.len() {
        if i + 1 >= input.len() {
            return Err(HapError::TruncatedTlv);
        }
        let tag = input[i];
        let len = input[i + 1] as usize;
        i += 2;
        if i + len > input.len() {
            return Err(HapError::TruncatedTlv);
        }
        let slice = &input[i..i + len];
        i += len;

        if let Some(last) = items.last_mut() {
            if last.tag == tag {
                if last.value.len().saturating_add(slice.len()) > MAX_TLV8_VALUE_BYTES {
                    return Err(HapError::LimitExceeded);
                }
                last.value.extend_from_slice(slice);
                continue;
            }
        }
        if items.len() >= MAX_TLV8_ITEMS {
            return Err(HapError::LimitExceeded);
        }
        items.push(TlvItem {
            tag,
            value: slice.to_vec(),
        });
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tlv8_roundtrip_handles_fragmentation() {
        let big = vec![0xABu8; 300];
        let items = vec![
            TlvItem {
                tag: TlvType::State as u8,
                value: vec![0x01],
            },
            TlvItem {
                tag: TlvType::PublicKey as u8,
                value: big.clone(),
            },
        ];
        let encoded = encode_tlv8(&items);
        let decoded = decode_tlv8(&encoded).expect("decode tlv8");
        assert_eq!(decoded.len(), 2);
        assert_eq!(decoded[0].value, vec![0x01]);
        assert_eq!(decoded[1].value, big);
    }

    #[test]
    fn tlv8_rejects_truncated_buffer() {
        assert_eq!(
            decode_tlv8(&[0x06, 0x04, 0x01]),
            Err(HapError::TruncatedTlv)
        );
        assert_eq!(decode_tlv8(&[0x06]), Err(HapError::TruncatedTlv));
    }

    #[test]
    fn tlv8_rejects_oversized_payloads_and_too_many_items() {
        let oversized = vec![0u8; MAX_TLV8_BYTES + 1];
        assert_eq!(decode_tlv8(&oversized), Err(HapError::LimitExceeded));

        let mut many_items = Vec::with_capacity((MAX_TLV8_ITEMS + 2) * 2);
        for idx in 0..=MAX_TLV8_ITEMS {
            many_items.push((idx % 2) as u8);
            many_items.push(0);
        }
        assert_eq!(decode_tlv8(&many_items), Err(HapError::LimitExceeded));

        let huge_value = encode_tlv8(&[TlvItem {
            tag: TlvType::PublicKey as u8,
            value: vec![0x55; MAX_TLV8_VALUE_BYTES + 1],
        }]);
        assert_eq!(decode_tlv8(&huge_value), Err(HapError::LimitExceeded));
    }
}
// Follows HAP TLV8 fragmentation rules (255-byte chunks per frame).
