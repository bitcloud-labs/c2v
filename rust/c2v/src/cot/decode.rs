//! CCP-1 b-m-r decoder -> NormalizedPlan (spec §6.6 step 4, §6.9). Reads route
//! geometry from links and the executable detail from the `__c2v` mission form.

use super::parse::{CotError, MAX_COT_BYTES};
use crate::plan::{norm_enum, NormalizedPlan, PlanWaypoint};
use quick_xml::events::Event as XmlEvent;
use quick_xml::Reader;
use std::collections::BTreeMap;

fn attr(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    for a in e.attributes().flatten() {
        if a.key.as_ref() == key.as_bytes() {
            if let Ok(v) = a.unescape_value() {
                return Some(v.into_owned());
            }
        }
    }
    None
}

fn local(e: &quick_xml::events::BytesStart) -> String {
    let n = e.name();
    let s = String::from_utf8_lossy(n.as_ref());
    s.rsplit(':').next().unwrap_or("").to_string()
}

struct LinkGeo {
    lat: f64,
    lon: f64,
}

pub fn decode_mission_ccp1(xml: &[u8]) -> Result<NormalizedPlan, CotError> {
    if xml.len() > MAX_COT_BYTES {
        return Err(CotError::TooLarge);
    }
    let head = String::from_utf8_lossy(xml);
    if head.contains("<!DOCTYPE") || head.contains("<!ENTITY") {
        return Err(CotError::Doctype);
    }
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();

    let mut links: Vec<LinkGeo> = Vec::new();
    let mut mission: BTreeMap<String, String> = BTreeMap::new();
    let mut defaults: BTreeMap<String, String> = BTreeMap::new();
    let mut wp_attrs: Vec<BTreeMap<String, String>> = Vec::new();
    let mut constraints: BTreeMap<String, String> = BTreeMap::new();
    let mut contingency: BTreeMap<String, String> = BTreeMap::new();
    let mut cot_type = String::new();

    loop {
        let ev = reader
            .read_event_into(&mut buf)
            .map_err(|e| CotError::Malformed(e.to_string()))?;
        match ev {
            XmlEvent::Eof => break,
            XmlEvent::DocType(_) => return Err(CotError::Doctype),
            XmlEvent::Start(e) | XmlEvent::Empty(e) => {
                match local(&e).as_str() {
                    "event" => cot_type = attr(&e, "type").unwrap_or_default(),
                    "link" => {
                        let lt = attr(&e, "type").unwrap_or_default();
                        if lt == "b-m-p-w" || lt == "b-m-p-c" {
                            let p = attr(&e, "point").unwrap_or_default();
                            let parts: Vec<&str> = p.split(',').collect();
                            if parts.len() >= 2 {
                                let lat = parts[0].trim().parse().map_err(|_| CotError::InvalidCoord)?;
                                let lon = parts[1].trim().parse().map_err(|_| CotError::InvalidCoord)?;
                                links.push(LinkGeo { lat, lon });
                            }
                        }
                    }
                    "mission" => {
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                            if let Ok(v) = a.unescape_value() {
                                mission.insert(k, v.into_owned());
                            }
                        }
                    }
                    "defaults" => {
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                            if let Ok(v) = a.unescape_value() {
                                defaults.insert(k, v.into_owned());
                            }
                        }
                    }
                    "wp" => {
                        let mut m = BTreeMap::new();
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                            if let Ok(v) = a.unescape_value() {
                                m.insert(k, v.into_owned());
                            }
                        }
                        wp_attrs.push(m);
                    }
                    "constraints" => {
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                            if let Ok(v) = a.unescape_value() {
                                constraints.insert(k, v.into_owned());
                            }
                        }
                    }
                    "contingency" => {
                        for a in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                            if let Ok(v) = a.unescape_value() {
                                contingency.insert(k, v.into_owned());
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        buf.clear();
    }

    if cot_type != "b-m-r" {
        return Err(CotError::Malformed(format!("expected b-m-r, got {cot_type}")));
    }

    let df = |m: &BTreeMap<String, String>, k: &str| -> Option<f64> {
        m.get(k).and_then(|v| v.parse().ok())
    };
    let di = |m: &BTreeMap<String, String>, k: &str| -> Option<i64> {
        m.get(k).and_then(|v| v.parse().ok())
    };

    let def_speed = df(&defaults, "speed_mps").unwrap_or(0.0);
    let def_vert = df(&defaults, "vertical_m").unwrap_or(0.0);
    let def_radius = df(&defaults, "radius_m").unwrap_or(10.0);

    let mut waypoints = Vec::new();
    for (idx, geo) in links.iter().enumerate() {
        let w = wp_attrs.get(idx);
        let speed = w.and_then(|m| df(m, "speed_mps")).unwrap_or(def_speed);
        let vert = w.and_then(|m| df(m, "vertical_m")).unwrap_or(def_vert);
        let radius = w.and_then(|m| df(m, "radius_m")).unwrap_or(def_radius);
        let loiter = w.and_then(|m| di(m, "loiter_s")).unwrap_or(0);
        let behavior = w
            .and_then(|m| m.get("behavior").cloned())
            .map(|b| norm_enum(&b))
            .unwrap_or_else(|| "TRANSIT".into());
        let id = w.and_then(|m| m.get("id").cloned()).unwrap_or_default();
        waypoints.push(PlanWaypoint {
            id,
            lat: geo.lat,
            lon: geo.lon,
            vertical_m: vert,
            speed_mps: speed,
            radius_m: radius,
            behavior,
            loiter_s: loiter,
        });
    }

    Ok(NormalizedPlan {
        vehicle_id: mission.get("vehicle_id").cloned().unwrap_or_default(),
        mission_type: norm_enum(mission.get("mission_type").map(|x| x.as_str()).unwrap_or("CUSTOM")),
        vertical_ref: mission.get("vertical_ref").cloned().unwrap_or_else(|| "DEPTH_DOWN".into()),
        waypoints,
        max_vertical_m: df(&constraints, "max_vertical_m").unwrap_or(0.0),
        min_vertical_m: df(&constraints, "min_vertical_m").unwrap_or(0.0),
        max_speed_mps: df(&constraints, "max_speed_mps").unwrap_or(0.0),
        max_duration_s: di(&constraints, "max_duration_s").unwrap_or(0),
        max_comms_blackout_s: di(&constraints, "max_comms_blackout_s").unwrap_or(0),
        min_battery_rtb_pct: di(&constraints, "min_battery_rtb_pct").unwrap_or(0),
        min_battery_abort_pct: di(&constraints, "min_battery_abort_pct").unwrap_or(0),
        on_comms_loss: contingency.get("on_comms_loss").map(|x| norm_enum(x)).unwrap_or_default(),
        on_low_battery: contingency.get("on_low_battery").map(|x| norm_enum(x)).unwrap_or_default(),
    })
}
