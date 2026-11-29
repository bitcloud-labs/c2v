//! CCP-1 byte-stable encoders (spec §6.3, §6.4). Output is UTF-8, LF line endings,
//! 2-space indent, attributes in the order shown, one space between attributes.

use crate::fmt::fmt_fixed;
use crate::types::{CommandDoc, MissionDoc, VerticalRef};

const HAE_UNKNOWN: &str = "9999999.0";
const XLESS: &str = "9999999.0";

/// Escape an XML attribute value (double-quoted context).
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn lat7(v: f64) -> String {
    fmt_fixed(v, 7)
}

/// Encode a MissionDoc as a CCP-1 b-m-r route.
pub fn encode_mission_ccp1(m: &MissionDoc) -> String {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str(&format!(
        "<event version=\"2.0\" uid=\"{}\" type=\"b-m-r\" how=\"h-g-i-g-o\" time=\"{}\" start=\"{}\" stale=\"{}\">\n",
        esc(&m.uid), esc(&m.time), esc(&m.start), esc(&m.stale)
    ));
    // anchor point = first waypoint lat/lon, hae unknown
    let (p_lat, p_lon) = match m.waypoints.first() {
        Some(wp) => (lat7(wp.position.lat_deg), lat7(wp.position.lon_deg)),
        None => ("0.0000000".to_string(), "0.0000000".to_string()),
    };
    s.push_str(&format!(
        "  <point lat=\"{}\" lon=\"{}\" hae=\"{}\" ce=\"{}\" le=\"{}\"/>\n",
        p_lat, p_lon, HAE_UNKNOWN, XLESS, XLESS
    ));
    s.push_str("  <detail>\n");
    s.push_str(&format!("    <contact callsign=\"{}\"/>\n", esc(&m.mission_name)));

    // links in order
    for (i, wp) in m.waypoints.iter().enumerate() {
        let hae = match m.vertical_ref {
            VerticalRef::AltitudeHae => match wp.position.vertical_m {
                Some(v) => fmt_fixed(v, 1),
                None => HAE_UNKNOWN.to_string(),
            },
            _ => HAE_UNKNOWN.to_string(),
        };
        s.push_str(&format!(
            "    <link uid=\"{}.wp.{}\" type=\"{}\" point=\"{},{},{}\" callsign=\"{}\" relation=\"c\"/>\n",
            esc(&m.uid),
            i,
            esc(&wp.cot_link_type),
            lat7(wp.position.lat_deg),
            lat7(wp.position.lon_deg),
            hae,
            esc(&wp.id)
        ));
    }

    // link_attr (only present attrs, fixed display order)
    let ra = &m.route_attrs;
    if ra.method.is_some() || ra.direction.is_some() || ra.routetype.is_some() || ra.order.is_some() {
        let mut parts = String::new();
        if let Some(v) = &ra.method {
            parts.push_str(&format!(" method=\"{}\"", esc(v)));
        }
        if let Some(v) = &ra.direction {
            parts.push_str(&format!(" direction=\"{}\"", esc(v)));
        }
        if let Some(v) = &ra.routetype {
            parts.push_str(&format!(" routetype=\"{}\"", esc(v)));
        }
        if let Some(v) = &ra.order {
            parts.push_str(&format!(" order=\"{}\"", esc(v)));
        }
        s.push_str(&format!("    <link_attr{}/>\n", parts));
    }

    // __c2v extension
    s.push_str("    <__c2v v=\"1.0\" profile=\"c2v_cot_1\">\n");
    s.push_str(&format!(
        "      <mission mission_id=\"{}\" vehicle_id=\"{}\" mission_type=\"{}\" vertical_ref=\"{}\" units=\"si\"/>\n",
        esc(&m.mission_id), esc(&m.vehicle_id), esc(&m.mission_type), m.vertical_ref.as_str()
    ));
    s.push_str(&format!(
        "      <defaults speed_mps=\"{}\" vertical_m=\"{}\" radius_m=\"{}\"/>\n",
        fmt_fixed(m.defaults.speed_mps, 3),
        fmt_fixed(m.defaults.vertical_m, 2),
        fmt_fixed(m.defaults.radius_m, 2)
    ));
    for (i, wp) in m.waypoints.iter().enumerate() {
        let mut attrs = format!(" i=\"{}\" id=\"{}\" behavior=\"{}\"", i, esc(&wp.id), esc(&wp.behavior));
        if let Some(v) = wp.speed_mps {
            attrs.push_str(&format!(" speed_mps=\"{}\"", fmt_fixed(v, 3)));
        }
        if let Some(v) = wp.position.vertical_m {
            attrs.push_str(&format!(" vertical_m=\"{}\"", fmt_fixed(v, 2)));
        }
        if let Some(v) = wp.radius_m {
            attrs.push_str(&format!(" radius_m=\"{}\"", fmt_fixed(v, 2)));
        }
        if let Some(v) = wp.loiter_s {
            attrs.push_str(&format!(" loiter_s=\"{}\"", v));
        }
        s.push_str(&format!("      <wp{}/>\n", attrs));
    }
    let c = &m.constraints;
    s.push_str(&format!(
        "      <constraints max_vertical_m=\"{}\" min_vertical_m=\"{}\" max_speed_mps=\"{}\" max_duration_s=\"{}\" max_comms_blackout_s=\"{}\" min_battery_rtb_pct=\"{}\" min_battery_abort_pct=\"{}\"/>\n",
        fmt_fixed(c.max_vertical_m, 2),
        fmt_fixed(c.min_vertical_m, 2),
        fmt_fixed(c.max_speed_mps, 3),
        c.max_duration_s,
        c.max_comms_blackout_s,
        c.min_battery_rtb_pct,
        c.min_battery_abort_pct
    ));
    for z in &m.zone_refs {
        s.push_str(&format!("      <zone_ref kind=\"{}\" id=\"{}\"/>\n", esc(&z.kind), esc(&z.id)));
    }
    for k in &m.keepouts {
        let mut attrs = format!(
            " id=\"{}\" kind=\"{}\" category=\"{}\" lat=\"{}\" lon=\"{}\" radius_m=\"{}\"",
            esc(&k.id), esc(&k.kind), esc(&k.category), lat7(k.lat), lat7(k.lon), fmt_fixed(k.radius_m, 2)
        );
        if let Some(v) = k.position_sigma_m {
            attrs.push_str(&format!(" position_sigma_m=\"{}\"", fmt_fixed(v, 2)));
        }
        attrs.push_str(&format!(" version=\"{}\"", esc(&k.version)));
        s.push_str(&format!("      <keepout{}/>\n", attrs));
    }
    if let Some(ct) = &m.contingency {
        s.push_str(&format!(
            "      <contingency on_comms_loss=\"{}\" on_low_battery=\"{}\" on_geofence_breach=\"{}\" on_sensor_fault=\"{}\" on_nav_degraded=\"{}\" max_comms_blackout_s=\"{}\" rtb_battery_pct=\"{}\" abort_battery_pct=\"{}\">\n",
            esc(&ct.on_comms_loss), esc(&ct.on_low_battery), esc(&ct.on_geofence_breach),
            esc(&ct.on_sensor_fault), esc(&ct.on_nav_degraded),
            ct.max_comms_blackout_s, ct.rtb_battery_pct, ct.abort_battery_pct
        ));
        if let Some(r) = &ct.rally {
            s.push_str(&format!(
                "        <rally lat=\"{}\" lon=\"{}\" vertical_m=\"{}\"/>\n",
                lat7(r.lat_deg), lat7(r.lon_deg), fmt_fixed(r.vertical_m.unwrap_or(0.0), 2)
            ));
        }
        if let Some(r) = &ct.recovery {
            s.push_str(&format!(
                "        <recovery lat=\"{}\" lon=\"{}\" vertical_m=\"{}\"/>\n",
                lat7(r.lat_deg), lat7(r.lon_deg), fmt_fixed(r.vertical_m.unwrap_or(0.0), 2)
            ));
        }
        s.push_str("      </contingency>\n");
    }
    s.push_str("    </__c2v>\n");
    s.push_str("  </detail>\n");
    s.push_str("</event>\n");
    s
}

/// Encode a CommandDoc as a CCP-1 t-x-c2v-task. Params are emitted sorted by name,
/// between the fixed leading attrs and `priority`.
pub fn encode_command_ccp1(cmd: &CommandDoc) -> String {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str(&format!(
        "<event version=\"2.0\" uid=\"{}\" type=\"t-x-c2v-task\" how=\"h-g-i-g-o\" time=\"{}\" start=\"{}\" stale=\"{}\">\n",
        esc(&cmd.uid), esc(&cmd.time), esc(&cmd.start), esc(&cmd.stale)
    ));
    s.push_str(&format!(
        "  <point lat=\"0.0000000\" lon=\"0.0000000\" hae=\"{}\" ce=\"{}\" le=\"{}\"/>\n",
        HAE_UNKNOWN, XLESS, XLESS
    ));
    s.push_str("  <detail>\n");
    s.push_str("    <__c2v v=\"1.0\" profile=\"c2v_cot_1\">\n");
    let mut attrs = format!(" command=\"{}\" target=\"{}\" command_id=\"{}\"", esc(&cmd.kind), esc(&cmd.target), esc(&cmd.command_id));
    if let Some(mid) = &cmd.mission_id {
        attrs.push_str(&format!(" mission_id=\"{}\"", esc(mid)));
    }
    // params sorted by name (BTreeMap already sorted)
    for (k, v) in &cmd.params {
        attrs.push_str(&format!(" {}=\"{}\"", k, esc(v)));
    }
    attrs.push_str(&format!(" priority=\"{}\"", esc(&cmd.priority)));
    s.push_str(&format!("      <task{}/>\n", attrs));
    s.push_str("    </__c2v>\n");
    s.push_str("  </detail>\n");
    s.push_str("</event>\n");
    s
}
