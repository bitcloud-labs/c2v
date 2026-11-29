//! c2v CoT profile CCP-1: parse, CTP-1 canonicalization, tasking key, encode, decode.
pub mod parse;
pub mod ctp;
pub mod key;
pub mod encode;
pub mod decode;

pub use parse::{parse_event, CotError, Event, Link};
pub use ctp::ctp1_canonical;
pub use key::{key_for_cot, key_for_event, payload_sha256_hex, tasking_key, KeyResult};
pub use encode::{encode_command_ccp1, encode_mission_ccp1};
pub use decode::decode_mission_ccp1;
