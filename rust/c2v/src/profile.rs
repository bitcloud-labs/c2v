//! lapris_json profile: decode the Lapris wire mission JSON into a NormalizedPlan
//! (spec §6.2, §6.8). Encoding stays in Poseidon C2 (LaprisMissionJson) for M1;
//! Q-D23 covers moving the encoder here.

use crate::plan::{norm_enum, NormalizedPlan, PlanWaypoint, KTS_TO_MPS};
use serde_json::Value;

fn f(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(|x| x.as_f64())
}
fn i(v: &Value, k: &str) -> Option<i64> {
    v.get(k).and_then(|x| x.as_i64())
}
fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string())
}

/// Decode lapris_json (depth-down UUV wire, knots) into a NormalizedPlan in SI.
pub fn decode_lapris_json(json: &str) -> Result<NormalizedPlan, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let default_speed_kts = f(&v, "default_speed_kts").unwrap_or(0.0);
    let default_depth_m = f(&v, "default_depth_m").unwrap_or(0.0);
    let default_radius_m = 10.0; // domain default when a waypoint omits radius

    let track = v.get("track").ok_or("missing track")?;
    let wps = track
        .get("waypoints")
        .and_then(|x| x.as_array())
        .ok_or("missing waypoints")?;
    let mut waypoints = Vec::new();
    for wp in wps {
        let pos = wp.get("position").ok_or("missing position")?;
        let lat = f(pos, "latitude_deg").ok_or("lat")?;
        let lon = f(pos, "longitude_deg").ok_or("lon")?;
        let depth = f(pos, "depth_m").unwrap_or(default_depth_m);
        let speed_kts = f(wp, "speed_kts").filter(|x| *x > 0.0).unwrap_or(default_speed_kts);
        let radius_m = f(wp, "radius_m").unwrap_or(default_radius_m);
        let loiter_s = i(wp, "loiter_secs").unwrap_or(0);
        let behavior = norm_enum(&s(wp, "behavior").unwrap_or_else(|| "Transit".into()));
        waypoints.push(PlanWaypoint {
            id: s(wp, "id").unwrap_or_default(),
            lat,
            lon,
            vertical_m: depth,
            speed_mps: speed_kts * KTS_TO_MPS,
            radius_m,
            behavior,
            loiter_s,
        });
    }

    let c = v.get("constraints").ok_or("missing constraints")?;
    let ct = v.get("contingency");

    Ok(NormalizedPlan {
        vehicle_id: s(&v, "vehicle_id").unwrap_or_default(),
        mission_type: norm_enum(&s(&v, "mission_type").unwrap_or_else(|| "Custom".into())),
        vertical_ref: "DEPTH_DOWN".into(), // lapris_json is depth-down by contract
        waypoints,
        max_vertical_m: f(c, "max_depth_m").unwrap_or(0.0),
        min_vertical_m: f(c, "min_depth_m").unwrap_or(0.0),
        max_speed_mps: f(c, "max_speed_kts").unwrap_or(0.0) * KTS_TO_MPS,
        max_duration_s: i(c, "max_duration_secs").unwrap_or(0),
        max_comms_blackout_s: i(c, "max_comms_blackout_secs").unwrap_or(0),
        min_battery_rtb_pct: f(c, "min_battery_rtb_pct").unwrap_or(0.0) as i64,
        min_battery_abort_pct: f(c, "min_battery_abort_pct").unwrap_or(0.0) as i64,
        on_comms_loss: ct
            .and_then(|x| s(x, "on_comms_loss"))
            .map(|x| norm_enum(&x))
            .unwrap_or_default(),
        on_low_battery: ct
            .and_then(|x| s(x, "on_low_battery"))
            .map(|x| norm_enum(&x))
            .unwrap_or_default(),
    })
}
