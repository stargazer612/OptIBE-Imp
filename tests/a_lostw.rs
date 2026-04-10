mod common;
pub use common::*;

use ibe_schemes::idealized::a_lostw::ALOSTW;

#[test]
fn alostw_minimal_ok() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn alostw_exact_match_ok() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn alostw_superior_ok() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn alostw_root_ok() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn alostw_minimal_fail() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_fail(scheme, "A", "B");
}

#[test]
fn alostw_hierarchy_mismatch_fail() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.b.C.D");
}

#[test]
fn alostw_inferior_fail() {
    let scheme = ALOSTW::new();
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn alostw_delegate_ok() {
    let scheme = ALOSTW::new();
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn alostw_delegate_minimal_ok() {
    let scheme = ALOSTW::new();
    test_hibe_delegate_ok(scheme, "A", "A.B", "B");
}

#[test]
fn alostw_delegate_superior_ok() {
    let scheme = ALOSTW::new();
    test_hibe_delegate_ok(scheme, "A.B", "A.B.C.D", "C");
}

#[test]
fn alostw_delegate_hierarchy_mismatch_fail() {
    let scheme = ALOSTW::new();
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D", "D");
}

#[test]
fn alostw_delegate_hierarchy_wrong_extension_fail() {
    let scheme = ALOSTW::new();
    test_hibe_delegate_fail(scheme, "A.B.C", "A.B.C.D", "E");
}
