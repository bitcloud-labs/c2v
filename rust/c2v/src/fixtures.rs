//! Canonical domain fixtures used to GENERATE and VERIFY the golden vectors.
//! The Kotlin module builds byte-identical equivalents in its test code.
//! `KTS = 0.514444`; speeds are stored in SI so JSON (kts) and CoT (m/s) agree.

use crate::types::*;
use std::collections::BTreeMap;

const KTS: f64 = 0.514444;

/// A minimal 2-waypoint TRANSIT route, depth-down UUV, matching the
/// lapris-mission-order fixture geometry (SF).
pub fn fixture_transit() -> MissionDoc {
    MissionDoc {
        mission_id: "MSN-POSEIDON-FIXTURE".into(),
        uid: "poseidon.sf.plan.MSN-POSEIDON-FIXTURE".into(),
        vehicle_id: "lapris-1".into(),
        mission_type: "TRANSIT".into(),
        vertical_ref: VerticalRef::DepthDown,
        mission_name: "Transit SF-1".into(),
        defaults: Defaults {
            speed_mps: 1.5 * KTS,
            vertical_m: 12.0,
            radius_m: 8.0,
        },
        waypoints: vec![
            Waypoint {
                id: "WP-0".into(),
                position: Wgs84 { lat_deg: 37.7749, lon_deg: -122.4194, vertical_m: Some(12.0) },
                cot_link_type: "b-m-p-w".into(),
                behavior: "TRANSIT".into(),
                speed_mps: Some(1.5 * KTS),
                radius_m: Some(8.0),
                loiter_s: Some(0),
            },
            Waypoint {
                id: "WP-1".into(),
                position: Wgs84 { lat_deg: 37.7754, lon_deg: -122.4188, vertical_m: Some(12.0) },
                cot_link_type: "b-m-p-c".into(),
                behavior: "TRANSIT".into(),
                speed_mps: Some(1.5 * KTS),
                radius_m: Some(8.0),
                loiter_s: Some(30),
            },
        ],
        constraints: Constraints {
            max_vertical_m: 50.0,
            min_vertical_m: 1.0,
            max_speed_mps: 5.0 * KTS,
            max_duration_s: 5400,
            max_comms_blackout_s: 1200,
            min_battery_rtb_pct: 25,
            min_battery_abort_pct: 10,
        },
        zone_refs: vec![],
        keepouts: vec![],
        contingency: Some(Contingency {
            on_comms_loss: "HOLD".into(),
            on_low_battery: "RTB".into(),
            on_geofence_breach: "SURFACE".into(),
            on_sensor_fault: "CONTINUE".into(),
            on_nav_degraded: "SURFACE".into(),
            max_comms_blackout_s: 1200,
            rtb_battery_pct: 25,
            abort_battery_pct: 10,
            rally: Some(Wgs84 { lat_deg: 37.7749, lon_deg: -122.4194, vertical_m: Some(0.0) }),
            recovery: None,
        }),
        time: "2026-11-29T05:00:00.000Z".into(),
        start: "2026-11-29T05:00:00.000Z".into(),
        stale: "2026-11-30T05:00:00.000Z".into(),
        route_attrs: RouteAttrs {
            method: Some("Watercraft".into()),
            direction: Some("Infil".into()),
            routetype: Some("Primary".into()),
            order: Some("Ascending Check Points".into()),
        },
    }
}

/// The lapris_json twin of `fixture_transit` (byte input for the parity vector).
pub fn fixture_transit_lapris_json() -> String {
    // Compact JSON in LaprisMissionJson field order.
    r#"{"id":"MSN-POSEIDON-FIXTURE","vehicle_id":"lapris-1","mission_type":"Transit","default_speed_kts":1.5,"default_depth_m":12.0,"track":{"waypoints":[{"id":"WP-0","position":{"latitude_deg":37.7749,"longitude_deg":-122.4194,"depth_m":12.0},"behavior":"Transit","speed_kts":1.5,"radius_m":8.0,"loiter_secs":0},{"id":"WP-1","position":{"latitude_deg":37.7754,"longitude_deg":-122.4188,"depth_m":12.0},"behavior":"Transit","speed_kts":1.5,"radius_m":8.0,"loiter_secs":30}],"total_distance_m":75.0,"estimated_duration_secs":120},"constraints":{"max_depth_m":50.0,"min_depth_m":1.0,"max_speed_kts":5.0,"min_battery_rtb_pct":25.0,"min_battery_abort_pct":10.0,"geofence":null,"geofence_zone_ids":[],"exclusion_zones":[],"max_duration_secs":5400,"max_comms_blackout_secs":1200},"contingency":{"rally_point":{"latitude_deg":37.7749,"longitude_deg":-122.4194,"depth_m":0.0},"recovery_point":null,"on_comms_loss":"Hold","on_low_battery":"ReturnToBase","on_geofence_breach":"Surface","on_sensor_fault":"Continue","on_nav_degraded":"Surface","max_comms_blackout_secs":1200,"rtb_battery_pct":25.0,"abort_battery_pct":10.0}}"#.to_string()
}

/// A fast-path ABORT command fixture.
pub fn fixture_abort_command() -> CommandDoc {
    let mut params = BTreeMap::new();
    params.insert("post_action".to_string(), "RTB".to_string());
    CommandDoc {
        command_id: "CMD-018f1b2c-0000-7000-8000-0000000000aa".into(),
        uid: "poseidon.sf.cmd.CMD-018f1b2c-0000-7000-8000-0000000000aa".into(),
        kind: "ABORT_MISSION".into(),
        target: "lapris-1".into(),
        mission_id: Some("MSN-POSEIDON-FIXTURE".into()),
        priority: "FLASH".into(),
        time: "2026-11-29T05:10:00.000Z".into(),
        start: "2026-11-29T05:10:00.000Z".into(),
        stale: "2026-11-29T05:15:00.000Z".into(),
        params,
    }
}
