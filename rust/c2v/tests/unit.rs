use c2v::fmt::{fmt_fixed, fmt_hae, norm_ctp_value};
use c2v::ids::*;

#[test]
fn fixed_point_round_half_even() {
    assert_eq!(fmt_fixed(0.771666, 3), "0.772");
    assert_eq!(fmt_fixed(2.5722200, 3), "2.572");
    assert_eq!(fmt_fixed(-0.0, 7), "0.0000000");
    assert_eq!(fmt_fixed(37.7749, 7), "37.7749000");
    assert_eq!(fmt_fixed(-122.4194, 7), "-122.4194000");
    assert_eq!(fmt_fixed(12.0, 2), "12.00");
    // half to even
    assert_eq!(fmt_fixed(0.125, 2), "0.12");
    assert_eq!(fmt_fixed(0.135, 2), "0.14");
}

#[test]
fn hae_unknown_values() {
    assert_eq!(fmt_hae(None), "u");
    assert_eq!(fmt_hae(Some(9_999_999.0)), "u");
    assert_eq!(fmt_hae(Some(f64::NAN)), "u");
    assert_eq!(fmt_hae(Some(12.34)), "12.3");
}

#[test]
fn ctp_value_escaping_and_nfc() {
    assert_eq!(norm_ctp_value("a|b=c\\d"), "a\\|b\\=c\\\\d");
    assert_eq!(norm_ctp_value("  two   spaces  "), "two spaces");
}

#[test]
fn id_scheme() {
    assert!(new_command_id().starts_with("CMD-"));
    assert!(new_mission_id().starts_with("MSN-"));
    assert_eq!(tak_command_id("abc"), "TAK-abc");
    assert_eq!(takm_mission_id("abc"), "TAKM-abc");
    assert_eq!(content_sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}
