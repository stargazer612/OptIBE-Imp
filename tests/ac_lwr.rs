mod common;
pub use common::*;

use ibe_schemes::idealized::ac_lwr::ACLWR;

#[test]
fn ac_lwr_minimal_ok() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn ac_lwr_exact_match_ok() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn ac_lwr_superior_ok() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn ac_lwr_root_ok() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn ac_lwr_minimal_fail() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_fail(scheme, "A", "B");
}

#[test]
fn ac_lwr_hierarchy_mismatch_fail() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.b.C.D");
}

#[test]
fn ac_lwr_inferior_fail() {
    let scheme = ACLWR::new();
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn ac_lwr_delegate_ok() {
    let scheme = ACLWR::new();
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn ac_lwr_delegate_minimal_ok() {
    let scheme = ACLWR::new();
    test_hibe_delegate_ok(scheme, "A", "A.B", "B");
}

#[test]
fn ac_lwr_delegate_superior_ok() {
    let scheme = ACLWR::new();
    test_hibe_delegate_ok(scheme, "A.B", "A.B.C.D", "C");
}

#[test]
fn ac_lwr_delegate_hierarchy_mismatch_fail() {
    let scheme = ACLWR::new();
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D", "D");
}

#[test]
fn ac_lwr_delegate_hierarchy_wrong_extension_fail() {
    let scheme = ACLWR::new();
    test_hibe_delegate_fail(scheme, "A.B.C", "A.B.C.D", "E");
}

#[test]
fn ac_lwr_multi_delegate_minimal_ok() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn ac_lwr_multi_delegate_root_ok() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "A",
        "A.B.C.D",
        vec![String::from("B"), String::from("C")],
    );
}

#[test]
fn ac_lwr_multi_delegate_superior_ok() {
    let scheme = ACLWR::new();
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G",
        vec![String::from("C"), String::from("D")],
    );
}
