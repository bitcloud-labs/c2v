//! Verifies the library reproduces the committed golden vectors bit-for-bit.
//! The Kotlin module runs the equivalent suite against the same files.

use c2v::cot::{decode_mission_ccp1, encode_command_ccp1, encode_mission_ccp1, key_for_cot, CotError};
use c2v::fixtures::*;
use c2v::ids::content_sha256_hex;
use c2v::profile::decode_lapris_json;
use std::fs;
use std::path::PathBuf;

fn vectors_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vectors")
}

fn read(p: &str) -> String {
    fs::read_to_string(vectors_dir().join(p)).unwrap_or_else(|e| panic!("read {p}: {e}"))
}

#[test]
fn ccp1_transit_encode_is_byte_exact() {
    let expected = read("cot-ccp1/transit-01/expected.cot.xml");
    let got = encode_mission_ccp1(&fixture_transit());
    assert_eq!(got, expected, "CCP-1 transit encode bytes drift");
    let expected_sha = read("cot-ccp1/transit-01/expected.content_sha256");
    assert_eq!(format!("{}\n", content_sha256_hex(got.as_bytes())), expected_sha);
}

#[test]
fn ccp1_command_encode_is_byte_exact() {
    let expected = read("cot-ccp1/command-abort-01/expected.cot.xml");
    let got = encode_command_ccp1(&fixture_abort_command());
    assert_eq!(got, expected);
}

#[test]
fn payload_parity_json_equals_cot() {
    let expected_plan = read("payload-parity/v1/transit-01/expected.plan.txt");
    let mission_json = read("payload-parity/v1/transit-01/mission.json");
    let mission_cot = read("payload-parity/v1/transit-01/mission.cot.xml");
    let plan_json = decode_lapris_json(&mission_json).unwrap().canonical();
    let plan_cot = decode_mission_ccp1(mission_cot.as_bytes()).unwrap().canonical();
    assert_eq!(plan_json, plan_cot, "JSON and CoT twins must decode to one plan");
    assert_eq!(plan_json, expected_plan, "plan drifted from committed vector");
}

#[test]
fn tasking_key_vectors_match() {
    for case in [
        "case01-base", "case02-resend-bumped-time", "case03-remarks-rename",
        "case04-attr-order-entities", "case05-wp-uid-regen", "case06-edit-move",
        "case07-reorder", "case08-invalid-lat",
    ] {
        let input = read(&format!("tak-tasking-key/v2/{case}/input.cot.xml"));
        let expected = read(&format!("tak-tasking-key/v2/{case}/expected.json"));
        match key_for_cot(input.as_bytes()) {
            Ok(k) => {
                assert!(expected.contains(&format!("\"payload_sha256\": \"{}\"", k.payload_sha256)),
                    "{case}: payload_sha256 {} not in expected", k.payload_sha256);
                assert!(expected.contains(&format!("\"tasking_key\": \"{}\"", k.tasking_key)),
                    "{case}: tasking_key {} not in expected", k.tasking_key);
            }
            Err(CotError::InvalidCoord) => {
                assert!(expected.contains("\"invalid\": true"), "{case}: expected invalid");
            }
            Err(e) => panic!("{case}: unexpected error {e:?}"),
        }
    }
}

#[test]
fn resend_same_key_edit_supersedes() {
    let base = key_for_cot(read("tak-tasking-key/v2/case01-base/input.cot.xml").as_bytes()).unwrap();
    for same in ["case02-resend-bumped-time", "case03-remarks-rename", "case04-attr-order-entities", "case05-wp-uid-regen"] {
        let k = key_for_cot(read(&format!("tak-tasking-key/v2/{same}/input.cot.xml")).as_bytes()).unwrap();
        assert_eq!(k.tasking_key, base.tasking_key, "{same} must be same key");
    }
    for sup in ["case06-edit-move", "case07-reorder"] {
        let k = key_for_cot(read(&format!("tak-tasking-key/v2/{sup}/input.cot.xml")).as_bytes()).unwrap();
        assert_ne!(k.tasking_key, base.tasking_key, "{sup} must supersede (new key)");
    }
}

/// M1 smoke (vehicle/sim decode path, via the SAME c2v crate Lapris consumes):
/// take the C2-authored CCP-1 route, verify its content_sha256 as the vehicle
/// would, decode it, and assert the resulting plan equals the lapris_json twin.
/// This is the decode half of the Lapris sim's prepare_mission path; the real
/// `lapris-sim` binary cannot be built here (see the delivery report).
#[test]
fn m1_sim_decode_path_runs_c2_authored_route() {
    let c2_authored = read("cot-ccp1/transit-01/expected.cot.xml");
    let claimed_sha = read("cot-ccp1/transit-01/expected.content_sha256");
    // vehicle digest check (spec §4.2 DIGEST_MISMATCH)
    let actual = format!("{}\n", content_sha256_hex(c2_authored.as_bytes()));
    assert_eq!(actual, claimed_sha, "vehicle would reject DIGEST_MISMATCH");
    // decode via the c2v crate -> plan
    let plan_cot = decode_mission_ccp1(c2_authored.as_bytes()).unwrap().canonical();
    // equals the JSON twin's plan (what today's JSON-only sim already runs)
    let json_twin = read("payload-parity/v1/transit-01/mission.json");
    let plan_json = decode_lapris_json(&json_twin).unwrap().canonical();
    assert_eq!(plan_cot, plan_json, "CoT route must execute as the JSON mission does");
}
