//! Tasking key v2: SHA-256 over CTP-1 payload, then keyed hash (spec §3.2).

use super::ctp::ctp1_canonical;
use super::parse::{parse_event, CotError, Event};
use crate::ids::{hex_lower, sha256_raw};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq)]
pub struct KeyResult {
    pub ctp1: String,
    pub payload_sha256: String,
    pub tasking_key: String,
}

pub fn payload_sha256_hex(ctp1: &str) -> String {
    hex_lower(&sha256_raw(ctp1.as_bytes()))
}

/// tasking_key = lowercase_hex( SHA-256( "c2v-tak-key-v2" 0x0A uid 0x0A hex(payload_sha256) )[0..16] )
pub fn tasking_key(uid: &str, payload_sha256_hex_str: &str) -> String {
    let mut h = Sha256::new();
    h.update(b"c2v-tak-key-v2");
    h.update([0x0A]);
    h.update(uid.as_bytes());
    h.update([0x0A]);
    h.update(payload_sha256_hex_str.as_bytes());
    let digest = h.finalize();
    hex_lower(&digest[0..16])
}

pub fn key_for_event(ev: &Event) -> Result<KeyResult, CotError> {
    let ctp1 = ctp1_canonical(ev)?;
    let payload = payload_sha256_hex(&ctp1);
    let key = tasking_key(&ev.uid, &payload);
    Ok(KeyResult {
        ctp1,
        payload_sha256: payload,
        tasking_key: key,
    })
}

pub fn key_for_cot(xml: &[u8]) -> Result<KeyResult, CotError> {
    let ev = parse_event(xml)?;
    key_for_event(&ev)
}
