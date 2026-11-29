//! ID scheme and content hashing (spec §3.1, §6.5).

use sha2::{Digest, Sha256};
use uuid::Uuid;

/// `CMD-<UUIDv7>` (time-ordered). C2-native command id.
pub fn new_command_id() -> String {
    format!("CMD-{}", Uuid::now_v7())
}

/// `MSN-<UUIDv7>` C2 mission id.
pub fn new_mission_id() -> String {
    format!("MSN-{}", Uuid::now_v7())
}

/// `TAK-<32 hex>` command id from a tasking key (§3.1).
pub fn tak_command_id(tasking_key: &str) -> String {
    format!("TAK-{tasking_key}")
}

/// `TAKM-<32 hex>` mission id from a tasking key (§3.1).
pub fn takm_mission_id(tasking_key: &str) -> String {
    format!("TAKM-{tasking_key}")
}

/// lowercase hex SHA-256 of the exact bytes (content_sha256, §6.5).
pub fn content_sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex_lower(&h.finalize())
}

pub fn sha256_raw(bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

pub fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}
