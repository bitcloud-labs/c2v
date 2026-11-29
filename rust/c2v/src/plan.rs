//! NormalizedPlan: the single decoder output both the JSON and CCP-1 decoders
//! must produce from twin missions (spec §6.6, §6.9). Comparison is by canonical
//! formatting at the CCP-1 precisions, so JSON (kts) and CoT (m/s) agree.

use crate::fmt::fmt_fixed;

/// 1 knot in m/s (mapping table §6.8; tolerance 0.002 kt).
pub const KTS_TO_MPS: f64 = 0.514444;

#[derive(Clone, Debug)]
pub struct PlanWaypoint {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub vertical_m: f64,
    pub speed_mps: f64,
    pub radius_m: f64,
    pub behavior: String,
    pub loiter_s: i64,
}

#[derive(Clone, Debug)]
pub struct NormalizedPlan {
    pub vehicle_id: String,
    pub mission_type: String,
    pub vertical_ref: String,
    pub waypoints: Vec<PlanWaypoint>,
    pub max_vertical_m: f64,
    pub min_vertical_m: f64,
    pub max_speed_mps: f64,
    pub max_duration_s: i64,
    pub max_comms_blackout_s: i64,
    pub min_battery_rtb_pct: i64,
    pub min_battery_abort_pct: i64,
    pub on_comms_loss: String,
    pub on_low_battery: String,
}

impl NormalizedPlan {
    /// Canonical string form at CCP-1 precisions; equality is string equality of this.
    pub fn canonical(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("vehicle_id={}\n", self.vehicle_id));
        s.push_str(&format!("mission_type={}\n", self.mission_type));
        s.push_str(&format!("vertical_ref={}\n", self.vertical_ref));
        for (i, w) in self.waypoints.iter().enumerate() {
            s.push_str(&format!(
                "wp{}={}|{}|{}|{}|{}|{}|{}\n",
                i,
                w.id,
                fmt_fixed(w.lat, 7),
                fmt_fixed(w.lon, 7),
                fmt_fixed(w.vertical_m, 2),
                fmt_fixed(w.speed_mps, 3),
                fmt_fixed(w.radius_m, 2),
                w.behavior,
            ));
            s.push_str(&format!("wp{}_loiter={}\n", i, w.loiter_s));
        }
        s.push_str(&format!("max_vertical_m={}\n", fmt_fixed(self.max_vertical_m, 2)));
        s.push_str(&format!("min_vertical_m={}\n", fmt_fixed(self.min_vertical_m, 2)));
        s.push_str(&format!("max_speed_mps={}\n", fmt_fixed(self.max_speed_mps, 3)));
        s.push_str(&format!("max_duration_s={}\n", self.max_duration_s));
        s.push_str(&format!("max_comms_blackout_s={}\n", self.max_comms_blackout_s));
        s.push_str(&format!("min_battery_rtb_pct={}\n", self.min_battery_rtb_pct));
        s.push_str(&format!("min_battery_abort_pct={}\n", self.min_battery_abort_pct));
        s.push_str(&format!("on_comms_loss={}\n", self.on_comms_loss));
        s.push_str(&format!("on_low_battery={}\n", self.on_low_battery));
        s
    }
}

/// Normalize a mission_type / behavior / contingency wire name to the enum-style name
/// used in CCP-1 (`TRANSIT`, `WAYPOINT`, `RTB`, ...). Accepts both forms.
pub fn norm_enum(raw: &str) -> String {
    let r = raw.trim();
    // Specific display-name mappings first (lapris_json CamelCase -> enum).
    match r {
        "AreaSurvey" => "AREA_SURVEY".into(),
        "CorridorSearch" => "CORRIDOR_SEARCH".into(),
        "TargetReacquire" => "TARGET_REACQUIRE".into(),
        "EnvironmentalMonitoring" => "ENV_MONITORING".into(),
        "InfrastructureInspection" => "INFRA_INSPECTION".into(),
        "AswPatrol" => "ASW_PATROL".into(),
        "Transit" => "TRANSIT".into(),
        "StationKeep" => "STATION_KEEP".into(),
        "Custom" => "CUSTOM".into(),
        // waypoint behaviors
        "Loiter" => "LOITER".into(),
        "Surface" => "SURFACE".into(),
        "Dive" => "DIVE".into(),
        "Inspect" => "INSPECT".into(),
        "Sample" => "SAMPLE".into(),
        "Relay" => "RELAY".into(),
        // contingency actions
        "Continue" => "CONTINUE".into(),
        "Hold" => "HOLD".into(),
        "ReturnToBase" => "RTB".into(),
        "Rally" => "RALLY".into(),
        "Abort" => "ABORT".into(),
        "EmergencySurface" => "EMERGENCY_SURFACE".into(),
        other => other.to_uppercase().replace([' ', '-'], "_"),
    }
}
