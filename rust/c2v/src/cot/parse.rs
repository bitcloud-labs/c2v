//! Hardened CoT XML reader for c2v profiles: no DTD/DOCTYPE, no external entities,
//! 64 KiB cap (spec §3.2.1). TAK protocol-v1 (protobuf) copies map to the same Event.

use quick_xml::events::Event as XmlEvent;
use quick_xml::Reader;
use std::collections::BTreeMap;

pub const MAX_COT_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum CotError {
    TooLarge,
    Doctype,
    Malformed(String),
    MissingEvent,
    InvalidCoord,
}

#[derive(Debug, Clone, Default)]
pub struct Link {
    pub link_type: String,
    pub point: String, // raw "lat,lon,hae"
    pub callsign: String,
}

#[derive(Debug, Clone, Default)]
pub struct Event {
    pub cot_type: String,
    pub uid: String,
    pub point_lat: Option<String>,
    pub point_lon: Option<String>,
    pub point_hae: Option<String>,
    pub links: Vec<Link>,
    pub link_attr: BTreeMap<String, String>,
    pub task_attrs: BTreeMap<String, String>,
    pub has_task: bool,
}

fn attr_value(e: &quick_xml::events::BytesStart, key: &str) -> Option<String> {
    for a in e.attributes().flatten() {
        if a.key.as_ref() == key.as_bytes() {
            if let Ok(v) = a.unescape_value() {
                return Some(v.into_owned());
            }
        }
    }
    None
}

fn local_name_bytes(name: &[u8]) -> String {
    let s = String::from_utf8_lossy(name);
    match s.rsplit(':').next() {
        Some(x) => x.to_string(),
        None => s.to_string(),
    }
}

fn handle_start(e: &quick_xml::events::BytesStart, ev: &mut Event, parent: Option<&str>) {
    let name = local_name_bytes(e.name().as_ref());
    match name.as_str() {
        "event" => {
            ev.cot_type = attr_value(e, "type").unwrap_or_default();
            ev.uid = attr_value(e, "uid").unwrap_or_default();
        }
        "point" if parent == Some("event") => {
            ev.point_lat = attr_value(e, "lat");
            ev.point_lon = attr_value(e, "lon");
            ev.point_hae = attr_value(e, "hae");
        }
        "link" => {
            ev.links.push(Link {
                link_type: attr_value(e, "type").unwrap_or_default(),
                point: attr_value(e, "point").unwrap_or_default(),
                callsign: attr_value(e, "callsign").unwrap_or_default(),
            });
        }
        "link_attr" => {
            for a in e.attributes().flatten() {
                let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                if let Ok(v) = a.unescape_value() {
                    ev.link_attr.insert(k, v.into_owned());
                }
            }
        }
        "task" => {
            ev.has_task = true;
            for a in e.attributes().flatten() {
                let k = String::from_utf8_lossy(a.key.as_ref()).to_string();
                if let Ok(v) = a.unescape_value() {
                    ev.task_attrs.insert(k, v.into_owned());
                }
            }
        }
        _ => {}
    }
}

pub fn parse_event(xml: &[u8]) -> Result<Event, CotError> {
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
    let mut ev = Event::default();
    let mut stack: Vec<String> = Vec::new();
    let mut seen_event = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Err(e) => return Err(CotError::Malformed(e.to_string())),
            Ok(XmlEvent::Eof) => break,
            Ok(XmlEvent::DocType(_)) => return Err(CotError::Doctype),
            Ok(XmlEvent::Start(e)) => {
                let parent = stack.last().cloned();
                handle_start(&e, &mut ev, parent.as_deref());
                let name = local_name_bytes(e.name().as_ref());
                if name == "event" {
                    seen_event = true;
                }
                stack.push(name);
            }
            Ok(XmlEvent::Empty(e)) => {
                let parent = stack.last().cloned();
                handle_start(&e, &mut ev, parent.as_deref());
                let name = local_name_bytes(e.name().as_ref());
                if name == "event" {
                    seen_event = true;
                }
            }
            Ok(XmlEvent::End(_)) => {
                stack.pop();
            }
            _ => {}
        }
        buf.clear();
    }
    if !seen_event {
        return Err(CotError::MissingEvent);
    }
    Ok(ev)
}
