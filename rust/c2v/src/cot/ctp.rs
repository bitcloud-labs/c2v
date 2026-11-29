//! CTP-1 canonical tasking payload (spec §3.2.1). Field whitelist, not XML C14N.

use super::parse::{CotError, Event};
use crate::fmt::{fmt_fixed, fmt_hae, norm_ctp_value};

/// Parse "lat,lon,hae" into formatted CTP coordinate triple, validating ranges.
/// Returns (lat7, lon7, hae) or InvalidCoord.
fn fmt_point(raw: &str) -> Result<(String, String, String), CotError> {
    let parts: Vec<&str> = raw.split(',').collect();
    if parts.len() < 2 {
        return Err(CotError::InvalidCoord);
    }
    let lat: f64 = parts[0].trim().parse().map_err(|_| CotError::InvalidCoord)?;
    let lon: f64 = parts[1].trim().parse().map_err(|_| CotError::InvalidCoord)?;
    if !(lat.is_finite() && lon.is_finite()) || !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(CotError::InvalidCoord);
    }
    let hae = parts.get(2).and_then(|h| h.trim().parse::<f64>().ok());
    Ok((fmt_fixed(lat, 7), fmt_fixed(lon, 7), fmt_hae(hae)))
}

fn is_route(cot_type: &str) -> bool {
    cot_type == "b-m-r"
}

fn is_point_tasking(cot_type: &str) -> bool {
    cot_type.starts_with("b-m-p") || cot_type.starts_with("t-")
}

/// Build the CTP-1 canonical text (bytes are UTF-8, LF-terminated incl. last line).
pub fn ctp1_canonical(ev: &Event) -> Result<String, CotError> {
    let mut lines: Vec<String> = Vec::new();
    lines.push("ctp=1".to_string());
    lines.push(format!("type={}", norm_ctp_value(&ev.cot_type)));

    // 3. pt= for point taskings (not routes)
    if is_point_tasking(&ev.cot_type) && !is_route(&ev.cot_type) {
        let lat = ev.point_lat.clone().ok_or(CotError::InvalidCoord)?;
        let lon = ev.point_lon.clone().ok_or(CotError::InvalidCoord)?;
        let raw = format!("{},{},{}", lat, lon, ev.point_hae.clone().unwrap_or_default());
        let (la, lo, ha) = fmt_point(&raw)?;
        lines.push(format!("pt={},{},{}", la, lo, ha));
    }

    // 4. wp lines for routes, in document order, i from 0
    if is_route(&ev.cot_type) {
        let mut i = 0;
        for link in &ev.links {
            if link.link_type == "b-m-p-w" || link.link_type == "b-m-p-c" {
                let (la, lo, ha) = fmt_point(&link.point)?;
                lines.push(format!(
                    "wp={}|{}|{},{},{}|{}",
                    i,
                    norm_ctp_value(&link.link_type),
                    la,
                    lo,
                    ha,
                    norm_ctp_value(&link.callsign)
                ));
                i += 1;
            }
        }
    }

    // 5. ra.<name>=<v> for routes: method, direction, routetype, order only, sorted by name
    if is_route(&ev.cot_type) {
        for name in ["direction", "method", "order", "routetype"] {
            // iterate sorted (ASCII) -- precomputed sorted order below
            let _ = name;
        }
        let allowed = ["method", "direction", "routetype", "order"];
        let mut selected: Vec<(&String, &String)> = ev
            .link_attr
            .iter()
            .filter(|(k, _)| allowed.contains(&k.as_str()))
            .collect();
        selected.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        for (k, v) in selected {
            lines.push(format!("ra.{}={}", k, norm_ctp_value(v)));
        }
    }

    // 6. task.<name>=<v> for tasking profile events, sorted by name
    if ev.has_task {
        let mut selected: Vec<(&String, &String)> = ev.task_attrs.iter().collect();
        selected.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        for (k, v) in selected {
            lines.push(format!("task.{}={}", k, norm_ctp_value(v)));
        }
    }

    // LF after every line including the last.
    let mut out = String::new();
    for l in lines {
        out.push_str(&l);
        out.push('\n');
    }
    Ok(out)
}
