//! Vehicle-agnostic domain types shared by both payload encoders (spec §2, §6).
//! SI units everywhere (m, m/s, s). No UUV-only fields are required.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayloadFormat {
    Json,
    Cot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerticalRef {
    DepthDown,
    AltitudeHae,
    AltitudeAgl,
    None,
}

impl VerticalRef {
    pub fn as_str(&self) -> &'static str {
        match self {
            VerticalRef::DepthDown => "DEPTH_DOWN",
            VerticalRef::AltitudeHae => "ALTITUDE_HAE",
            VerticalRef::AltitudeAgl => "ALTITUDE_AGL",
            VerticalRef::None => "NONE",
        }
    }
}

/// WGS84 point. `vertical_m` carries depth or altitude per the mission's `vertical_ref`.
/// `None` means "use the mission default".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wgs84 {
    pub lat_deg: f64,
    pub lon_deg: f64,
    #[serde(default)]
    pub vertical_m: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waypoint {
    pub id: String,
    pub position: Wgs84,
    /// link CoT type: "b-m-p-w" (waypoint) or "b-m-p-c" (checkpoint)
    pub cot_link_type: String,
    pub behavior: String,
    /// None = use defaults
    #[serde(default)]
    pub speed_mps: Option<f64>,
    #[serde(default)]
    pub radius_m: Option<f64>,
    #[serde(default)]
    pub loiter_s: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Defaults {
    pub speed_mps: f64,
    pub vertical_m: f64,
    pub radius_m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Constraints {
    pub max_vertical_m: f64,
    pub min_vertical_m: f64,
    pub max_speed_mps: f64,
    pub max_duration_s: i64,
    pub max_comms_blackout_s: i64,
    pub min_battery_rtb_pct: i64,
    pub min_battery_abort_pct: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keepout {
    pub id: String,
    pub kind: String,
    pub category: String,
    pub lat: f64,
    pub lon: f64,
    pub radius_m: f64,
    #[serde(default)]
    pub position_sigma_m: Option<f64>,
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZoneRef {
    pub kind: String, // geofence | exclusion
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contingency {
    pub on_comms_loss: String,
    pub on_low_battery: String,
    pub on_geofence_breach: String,
    pub on_sensor_fault: String,
    pub on_nav_degraded: String,
    pub max_comms_blackout_s: i64,
    pub rtb_battery_pct: i64,
    pub abort_battery_pct: i64,
    #[serde(default)]
    pub rally: Option<Wgs84>,
    #[serde(default)]
    pub recovery: Option<Wgs84>,
}

/// One domain mission. Feeds the lapris_json encoder and the CCP-1 encoder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissionDoc {
    /// Poseidon MSN- id (or external).
    pub mission_id: String,
    /// CoT lineage uid (plan id). CoT-only; absent in JSON.
    pub uid: String,
    pub vehicle_id: String,
    pub mission_type: String,
    pub vertical_ref: VerticalRef,
    pub mission_name: String,
    pub defaults: Defaults,
    pub waypoints: Vec<Waypoint>,
    pub constraints: Constraints,
    #[serde(default)]
    pub zone_refs: Vec<ZoneRef>,
    #[serde(default)]
    pub keepouts: Vec<Keepout>,
    #[serde(default)]
    pub contingency: Option<Contingency>,
    /// CoT meta (authoring time / stale), RFC3339 UTC strings. Not in JSON, not hashed into the key.
    pub time: String,
    pub start: String,
    pub stale: String,
    /// CoT route attributes (CTP-1 ra.*): method/direction/routetype/order.
    #[serde(default)]
    pub route_attrs: RouteAttrs,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct RouteAttrs {
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub direction: Option<String>,
    #[serde(default)]
    pub routetype: Option<String>,
    #[serde(default)]
    pub order: Option<String>,
}

/// A C2-authored command (spec §4.3, §6.4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommandDoc {
    pub command_id: String,
    pub uid: String,
    pub kind: String, // CommandKind name
    pub target: String,
    #[serde(default)]
    pub mission_id: Option<String>,
    pub priority: String,
    pub time: String,
    pub start: String,
    pub stale: String,
    /// typed SI params as name->value strings, emitted as task attributes (sorted by name).
    #[serde(default)]
    pub params: std::collections::BTreeMap<String, String>,
}
