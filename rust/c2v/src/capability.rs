//! Capability + fast-path policy types (spec §4.1, §10.5, §10.8), extended for
//! draft.5 per Lapris §17 items 5 and 6. Vehicle-agnostic.

use serde::{Deserialize, Serialize};

/// draft.5 item 5: mission and command payload formats advertised separately, so
/// advertising `cot:c2v_cot_1` for missions does NOT authorize CCP-1 commands.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PayloadCapability {
    /// e.g. ["json:lapris_json", "cot:c2v_cot_1"]
    pub mission_payload_formats: Vec<String>,
    /// e.g. ["json:lapris_json"] until V2/V5 adds CCP-1 commands
    pub command_payload_formats: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PostAbortAction {
    Hold,
    SafeState,
}

/// draft.5 item 6: fast-path fields on CapabilityReport.tak_direct.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TakDirectCapability {
    pub supported: bool,
    pub local_enabled: bool,
    pub c2_enabled: bool,
    pub effective: bool,
    /// item 1/6: per-vehicle fast-path switch, default true. When false, C2 must
    /// suppress Path A AUTO_RELEASE and the vehicle stores Path B abort/hold for review.
    pub safety_fast_path: bool,
    /// item 2/6: per-sender-per-vehicle sliding-window limit (default 6).
    pub fast_path_rate_per_min: u32,
    /// item 3/6: configured non-moving post-abort action.
    pub post_abort_action: PostAbortAction,
    pub sa_publisher_vehicle: bool,
}

impl Default for TakDirectCapability {
    fn default() -> Self {
        TakDirectCapability {
            supported: false,
            local_enabled: false,
            c2_enabled: false,
            effective: false,
            safety_fast_path: true,
            fast_path_rate_per_min: 6,
            post_abort_action: PostAbortAction::Hold,
            sa_publisher_vehicle: true,
        }
    }
}
