//! Golden-vector generator. Writes vectors/ from the library + authored CoT inputs.
//! Run: `cargo run --bin gen_vectors -- <vectors_dir>`

use c2v::cot::{decode_mission_ccp1, encode_command_ccp1, encode_mission_ccp1, key_for_cot};
use c2v::ids::content_sha256_hex;
use c2v::profile::decode_lapris_json;
use c2v::fixtures::*;
use std::fs;
use std::path::Path;

fn write(p: &Path, bytes: &[u8]) {
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, bytes).unwrap();
}

fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            _ => o.push(c),
        }
    }
    o
}

fn tasking_key_inputs() -> Vec<(&'static str, &'static str, &'static str)> {
    // (case name, declared relation to base, raw CoT XML)
    vec![
        ("case01-base", "base", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="w0" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case02-resend-bumped-time", "same", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="m-g" time="2026-11-29T05:30:11Z" start="2026-11-29T05:30:11Z" stale="2026-11-29T07:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="55.0" le="12.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="w0" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case03-remarks-rename", "same", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="3.0" le="3.0"/>
  <detail>
    <contact callsign="Route Bravo"/>
    <remarks>hold position until further notice</remarks>
    <link uid="w0" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case04-attr-order-entities", "same", r#"<?xml version="1.0"?>
<event    type="b-m-r"   version="2.0"  uid="TAK-ROUTE-1"  how="h-e"
   time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lon="-122.4194000" lat="37.7749000" hae="9999999.0"  ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link relation="c" uid="w0" callsign="S&#80;" point="37.7749000,-122.4194000,9999999.0" type="b-m-p-w"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr order="Ascending Check Points" method="Watercraft" routetype="Primary" direction="Infil"/>
  </detail>
</event>"#),
        ("case05-wp-uid-regen", "same", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="regen-xyz-9" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="regen-abc-2" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case06-edit-move", "supersedes", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="w0" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="w1" type="b-m-p-c" point="37.8000000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case07-reorder", "supersedes", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link uid="w0" type="b-m-p-w" point="37.7749000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
        ("case08-invalid-lat", "invalid", r#"<?xml version="1.0"?>
<event version="2.0" uid="TAK-ROUTE-1" type="b-m-r" how="h-e" time="2026-11-29T05:00:00Z" start="2026-11-29T05:00:00Z" stale="2026-11-29T06:00:00Z">
  <point lat="37.7749000" lon="-122.4194000" hae="9999999.0" ce="9999999.0" le="9999999.0"/>
  <detail>
    <contact callsign="Route Alpha"/>
    <link uid="w0" type="b-m-p-w" point="91.0000000,-122.4194000,9999999.0" callsign="SP" relation="c"/>
    <link uid="w1" type="b-m-p-c" point="37.7754000,-122.4188000,9999999.0" callsign="CP1" relation="c"/>
    <link_attr method="Watercraft" direction="Infil" routetype="Primary" order="Ascending Check Points"/>
  </detail>
</event>"#),
    ]
}

fn main() {
    let dir = std::env::args().nth(1).expect("vectors dir arg");
    let root = Path::new(&dir);
    let mut manifest = String::from("{\n  \"schema_version\": \"1.0\",\n  \"key_version\": \"c2v-tak-key-v2\",\n  \"profile\": \"c2v_cot_1\",\n  \"cases\": [\n");
    let mut entries: Vec<String> = Vec::new();

    // --- cot-ccp1 encode vectors ---
    let m = fixture_transit();
    let xml = encode_mission_ccp1(&m);
    let sha = content_sha256_hex(xml.as_bytes());
    write(&root.join("cot-ccp1/transit-01/expected.cot.xml"), xml.as_bytes());
    write(&root.join("cot-ccp1/transit-01/expected.content_sha256"), format!("{}\n", sha).as_bytes());
    entries.push(format!("    {{\"vector\": \"cot-ccp1/transit-01\", \"content_sha256\": \"{}\"}}", sha));

    let cmd = fixture_abort_command();
    let cxml = encode_command_ccp1(&cmd);
    let csha = content_sha256_hex(cxml.as_bytes());
    write(&root.join("cot-ccp1/command-abort-01/expected.cot.xml"), cxml.as_bytes());
    write(&root.join("cot-ccp1/command-abort-01/expected.content_sha256"), format!("{}\n", csha).as_bytes());
    entries.push(format!("    {{\"vector\": \"cot-ccp1/command-abort-01\", \"content_sha256\": \"{}\"}}", csha));

    // --- payload-parity vector ---
    let lj = fixture_transit_lapris_json();
    let plan_json = decode_lapris_json(&lj).unwrap().canonical();
    let plan_cot = decode_mission_ccp1(xml.as_bytes()).unwrap().canonical();
    assert_eq!(plan_json, plan_cot, "parity: JSON and CoT plans must match");
    write(&root.join("payload-parity/v1/transit-01/mission.json"), lj.as_bytes());
    write(&root.join("payload-parity/v1/transit-01/mission.cot.xml"), xml.as_bytes());
    write(&root.join("payload-parity/v1/transit-01/expected.plan.txt"), plan_json.as_bytes());

    // --- tasking-key vectors ---
    let cases = tasking_key_inputs();
    let base_key = {
        let k = key_for_cot(cases[0].2.as_bytes()).unwrap();
        k.tasking_key.clone()
    };
    for (name, declared, raw) in &cases {
        write(&root.join(format!("tak-tasking-key/v2/{}/input.cot.xml", name)), raw.as_bytes());
        match key_for_cot(raw.as_bytes()) {
            Ok(k) => {
                let relation = if k.tasking_key == base_key { "same" } else { "supersedes" };
                let exp = format!(
                    "{{\n  \"ctp1\": \"{}\",\n  \"payload_sha256\": \"{}\",\n  \"tasking_key\": \"{}\",\n  \"relation_to_base\": \"{}\",\n  \"declared\": \"{}\"\n}}\n",
                    json_escape(&k.ctp1), k.payload_sha256, k.tasking_key, relation, declared
                );
                write(&root.join(format!("tak-tasking-key/v2/{}/expected.json", name)), exp.as_bytes());
                entries.push(format!("    {{\"vector\": \"tak-tasking-key/v2/{}\", \"tasking_key\": \"{}\", \"relation\": \"{}\"}}", name, k.tasking_key, relation));
            }
            Err(e) => {
                let exp = format!("{{\n  \"invalid\": true,\n  \"error\": \"{:?}\",\n  \"declared\": \"{}\"\n}}\n", e, declared);
                write(&root.join(format!("tak-tasking-key/v2/{}/expected.json", name)), exp.as_bytes());
                entries.push(format!("    {{\"vector\": \"tak-tasking-key/v2/{}\", \"invalid\": true}}", name));
            }
        }
    }

    manifest.push_str(&entries.join(",\n"));
    manifest.push_str("\n  ]\n}\n");
    write(&root.join("MANIFEST.json"), manifest.as_bytes());
    println!("vectors written to {}", dir);
    println!("base tasking_key = {}", base_key);
}
