mod common;
pub use common::*;

use ibe_schemes::idealized::hiberella::Hiberella;

#[test]
fn hiberella_minimal_ok() {
    const KEY_PARTITION_SIZE: usize = 1;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn hiberella_minimal_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn hiberella_minimal_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A");
}

#[test]
fn hiberella_exact_match_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_exact_match_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_exact_match_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_exact_match_multi_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_exact_match_multi_partition_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_superior_single_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 8;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_superior_single_partition_ct_partition_div_1_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_superior_single_partition_ct_partition_div_2_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_superior_single_partition_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_superior_multi_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_superior_multi_level_multi_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_superior_multi_level_multi_partition_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_root_single_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn hiberella_root_minimal_partition_ok() {
    const KEY_PARTITION_SIZE: usize = 1;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A", "A.B.C");
}

#[test]
fn hiberella_minimal_fail() {
    const KEY_PARTITION_SIZE: usize = 1;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A", "B");
}

#[test]
fn hiberella_hierarchy_mismatch_single_partition_fail() {
    const KEY_PARTITION_SIZE: usize = 5;
    const CT_PARTITION_SIZE: usize = 5;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.b.C.D");
}

#[test]
fn hiberella_hierarchy_mismatch_perfect_partition_fail() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "a.B.C.D", "A.b.C.D");
}

#[test]
fn hiberella_hierarchy_mismatch_multi_partition_ct_partition_div_fail() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "a.b.c.d.e", "A.b.C.D.E");
}

#[test]
fn hiberella_inferior_ct_partition_equal_fail() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn hiberella_inferior_ct_partition_one_fail() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn hiberella_inferior_ct_partition_div_fail() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D.E.F", "A.B.C.D");
}

#[test]
fn hiberella_inferior_minimal_partition_ct_partition_equal_fail() {
    const KEY_PARTITION_SIZE: usize = 1;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn hiberella_inferior_large_parition_fail() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_fail(scheme, "A.B.C.D", "A.B.C");
}

#[test]
fn hiberella_delegate_single_partition_space_left_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_ct_partition_div_1_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_ct_partition_div_2_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_multi_partition_space_left_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", "E");
}

#[test]
fn hiberella_delegate_multi_partition_space_left_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", "E");
}

#[test]
fn hiberella_delegate_multi_partition_fully_filled_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_new_partition_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_new_partition_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_multi_partition_new_partition_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G", "G");
}

#[test]
fn hiberella_delegate_hierarchy_mismatch_fail() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_superior_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_superior_ct_partition_div_1_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_superior_ct_partition_div_2_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F", "D");
}

#[test]
fn hiberella_delegate_single_partition_space_left_superior_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_superior_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_superior_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E", "D");
}

#[test]
fn hiberella_delegate_single_partition_fully_filled_superior_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E", "D");
}

#[test]
fn hiberella_delegate_multi_partition_space_left_superior_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G", "E");
}

#[test]
fn hiberella_delegate_multi_partition_fully_filled_superior_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O", "D");
}

#[test]
fn hiberella_delegate_multi_partition_fully_filled_superior_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 12;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O", "D");
}

#[test]
fn hiberella_delegate_single_partition_new_partition_superior_ct_partition_one_ok() {
    const KEY_PARTITION_SIZE: usize = 2;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B", "A.B.C.D", "C");
}

#[test]
fn hiberella_delegate_multi_partition_new_partition_superior_ct_partition_equal_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H", "G");
}

#[test]
fn hiberella_delegate_hierarchy_mismatch_superior_fail() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.b.C", "A.B.C.D.E", "D");
}

#[test]
fn hiberella_delegate_hierarchy_wrong_extension_fail() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_delegate_fail(scheme, "A.B.C", "A.B.C.D", "E");
}

#[test]
fn hiberella_multi_delegate_single_partition_space_left_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 8;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_multi_delegate_single_partition_space_left_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 8;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_multi_delegate_single_partition_fully_filled_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_multi_delegate_single_partition_overflow_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_multi_delegate_multi_partition_space_left_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_multi_delegate_multi_partition_space_left_ct_partition_div_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_multi_delegate_multi_partition_fully_filled_ok() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_multi_delegate_multi_partition_overflow_ok() {
    const KEY_PARTITION_SIZE: usize = 3;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}
