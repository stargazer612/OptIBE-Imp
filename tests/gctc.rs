mod common;
pub use common::*;

use ibe_schemes::idealized::gctc::GCTC;

#[test]
fn gctc_minimal_ok() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn gctc_minimal_large_partition_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn gctc_exact_match_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn gctc_exact_match_perfect_partition_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn gctc_exact_match_multi_partition_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn gctc_exact_match_minimal_partition_ok() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn gctc_superior_single_partition_ok() {
    const PARTITION_SIZE: usize = 7;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn gctc_superior_multi_partition_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn gctc_superior_multi_level_multi_partition_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn gctc_root_single_partition_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn gctc_root_minimal_partition_ok() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn gctc_minimal_fail() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A", "B");
}

#[test]
fn gctc_hierarchy_mismatch_single_partition_fail() {
    const PARTITION_SIZE: usize = 5;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.b.C.D");
}

#[test]
fn gctc_hierarchy_mismatch_perfect_partition_fail() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "a.B.C.D", "A.b.C.D");
}

#[test]
fn gctc_hierarchy_mismatch_multi_partition_fail() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "a.b.c.d", "A.b.C.D");
}

#[test]
fn gctc_inferior_fail() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn gctc_inferior_minimal_partition_fail() {
    const PARTITION_SIZE: usize = 1;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn gctc_inferior_large_parition_fail() {
    const PARTITION_SIZE: usize = 6;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn gctc_delegate_single_partition_space_left_ok() {
    const PARTITION_SIZE: usize = 6;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn gctc_delegate_single_partition_fully_filled_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn gctc_delegate_multi_partition_space_left_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", "E");
}

#[test]
fn gctc_delegate_multi_partition_fully_filled_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn gctc_delegate_single_partition_new_partition_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn gctc_delegate_multi_partition_new_partition_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G", "G");
}

#[test]
fn gctc_delegate_hierarchy_mismatch_fail() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D", "D");
}

#[test]
fn gctc_delegate_single_partition_space_left_superior_ok() {
    const PARTITION_SIZE: usize = 6;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F", "D");
}

#[test]
fn gctc_delegate_single_partition_fully_filled_superior_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E", "D");
}

#[test]
fn gctc_delegate_multi_partition_space_left_superior_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G", "E");
}

#[test]
fn gctc_delegate_multi_partition_fully_filled_superior_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O", "D");
}

#[test]
fn gctc_delegate_single_partition_new_partition_superior_ok() {
    const PARTITION_SIZE: usize = 2;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B", "A.B.C.D", "C");
}

#[test]
fn gctc_delegate_multi_partition_new_partition_superior_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H", "G");
}

#[test]
fn gctc_delegate_hierarchy_mismatch_superior_fail() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D.E", "D");
}

#[test]
fn gctc_delegate_hierarchy_wrong_extension_fail() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.B.C", "A.B.C.D", "E");
}

#[test]
fn gctc_multi_delegate_single_partition_space_left_ok() {
    const PARTITION_SIZE: usize = 8;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn gctc_multi_delegate_single_partition_fully_filled_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn gctc_multi_delegate_single_partition_overflow_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn gctc_multi_delegate_multi_partition_space_left_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn gctc_multi_delegate_multi_partition_fully_filled_ok() {
    const PARTITION_SIZE: usize = 4;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn gctc_multi_delegate_multi_partition_overflow_ok() {
    const PARTITION_SIZE: usize = 3;
    let scheme = GCTC::new(PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}
