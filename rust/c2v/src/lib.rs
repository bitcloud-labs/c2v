//! # c2v — Bit Cloud Labs C2 ↔ Vehicle contract library
//!
//! Robot-agnostic. Implements the parts of `c2v` v1.0-draft.5 that must agree
//! bit-for-bit across languages (spec §8.6.1): CCP-1 CoT encode/decode, the
//! CTP-1 canonical payload, tasking key v2, id generation, content_sha256, and
//! the `lapris_json` parity path.
//!
//! In-house / proprietary; license TBD (see repo README).

pub mod fmt;
pub mod types;
pub mod ids;
pub mod plan;
pub mod profile;
pub mod capability;
pub mod command_kind;
pub mod cot;
pub mod fixtures;

pub use capability::{PayloadCapability, PostAbortAction, TakDirectCapability};
pub use command_kind::CommandKind;
pub use cot::{
    decode_mission_ccp1, encode_command_ccp1, encode_mission_ccp1, key_for_cot, key_for_event,
    ctp1_canonical, parse_event, payload_sha256_hex, tasking_key, CotError, Event, KeyResult,
};
pub use ids::{content_sha256_hex, new_command_id, new_mission_id, tak_command_id, takm_mission_id};
pub use plan::NormalizedPlan;
pub use profile::decode_lapris_json;
pub use types::{CommandDoc, MissionDoc, VerticalRef, Waypoint, Wgs84};
