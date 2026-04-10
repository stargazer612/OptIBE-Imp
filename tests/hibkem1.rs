mod common;
pub use common::*;

use ibe_schemes::standard::hibkem1::HIBKEM1;

#[test]
fn hibkem1_enc_dec_level1_ok() {
    let scheme = HIBKEM1::new(2, 1, 8);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn hibkem1_enc_dec_level2_ok() {
    let scheme = HIBKEM1::new(2, 2, 8);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hibkem1_enc_dec_level3_ok() {
    let scheme = HIBKEM1::new(2, 3, 8);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hibkem1_enc_dec_level4_ok() {
    let scheme = HIBKEM1::new(2, 4, 8);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hibkem1_hierarchy_mismatch_fail() {
    let scheme = HIBKEM1::new(2, 4, 8);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.b.C.D");
}

#[test]
fn hibkem1_delegate_l1_to_l2_ok() {
    let scheme = HIBKEM1::new(2, 2, 8);
    test_hibe_delegate_ok(scheme, "A", "A.B", "B");
}

#[test]
fn hibkem1_delegate_l2_to_l3_ok() {
    let scheme = HIBKEM1::new(2, 3, 8);
    test_hibe_delegate_ok(scheme, "A.B", "A.B.C", "C");
}

#[test]
fn hibkem1_delegate_l3_to_l4_ok() {
    let scheme = HIBKEM1::new(2, 4, 8);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hibkem1_delegate_hierarchy_mismatch_fail() {
    let scheme = HIBKEM1::new(2, 4, 8);
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D", "D");
}

#[test]
fn hibkem1_wrong_identity_fail() {
    let scheme = HIBKEM1::new(2, 3, 8);
    test_hibe_decrypt_fail(scheme, "A.B.C", "X.Y.Z");
}

#[test]
fn hibkem1_child_cannot_decrypt_parent_fail() {
    let scheme = HIBKEM1::new(2, 3, 8);
    test_hibe_decrypt_fail(scheme, "A.B.C", "A.B");
}

#[test]
fn hibkem1_wrong_depth_fail() {
    let scheme = HIBKEM1::new(2, 3, 8);
    test_hibe_decrypt_fail(scheme, "A.B.C", "A.B");
}
