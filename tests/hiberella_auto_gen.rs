mod common;
pub use common::*;

use ibe_schemes::idealized::hiberella::Hiberella;

#[test]
fn hiberella_auto_gen_test_0() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_1() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_2() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_3() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_4() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_5() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_6() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_7() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_8() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_9() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_10() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_11() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_12() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_13() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_14() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_15() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_16() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_17() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_18() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_19() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_20() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_21() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_22() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_23() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_24() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_25() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_26() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_27() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_28() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_29() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_30() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_31() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_32() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_33() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_34() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_35() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_36() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_37() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_38() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_39() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_40() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_41() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_42() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_43() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_44() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_45() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_46() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_47() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_48() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_49() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_50() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_51() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_52() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_53() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_54() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_55() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_56() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_57() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_58() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_59() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_60() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_61() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_62() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_63() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_64() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_65() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K.L", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_66() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_67() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_68() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_69() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_70() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_71() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_72() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_73() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_74() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_75() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_76() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_77() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_78() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_79() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_80() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_81() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_82() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_83() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_84() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_85() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_86() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_87() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_88() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_89() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_90() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_91() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_92() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_93() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_94() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_95() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_96() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_97() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_98() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_99() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_100() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_101() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_102() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_103() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_104() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_105() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_106() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_107() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_108() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_109() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_110() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_111() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_112() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_113() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_114() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_115() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_116() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_117() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_118() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_119() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_120() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_121() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_122() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_123() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_124() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_125() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_126() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_127() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_128() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_129() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_130() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_131() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_132() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_133() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_134() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_135() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_136() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_137() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_138() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_139() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_140() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_141() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_142() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_143() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_144() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_145() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_146() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_147() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_148() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_149() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_150() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_151() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_152() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_153() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_154() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_155() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_156() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_157() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_158() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_159() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_160() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_161() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_162() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_163() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_164() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_165() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_166() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_167() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_168() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_169() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_170() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_171() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_172() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_173() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_174() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_175() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_176() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_177() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_178() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_179() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_180() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_181() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_182() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_183() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_184() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_185() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K.L", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_186() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_187() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_188() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_189() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_190() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_191() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_192() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_193() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_194() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_195() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_196() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_197() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_198() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_199() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_200() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_201() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_202() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_203() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_204() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_205() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_206() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_207() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_208() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_209() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_210() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_211() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_212() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_213() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_214() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_215() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_216() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_217() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_218() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_219() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_220() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_221() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_222() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_223() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_224() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_225() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_226() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_227() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_228() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_229() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_230() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_231() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_232() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_233() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_234() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_235() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_236() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_237() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_238() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_239() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_240() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_241() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_242() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_243() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_244() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_245() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_246() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_247() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_248() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_249() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_250() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_251() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_252() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_253() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_254() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_255() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_256() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_257() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_258() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_259() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_260() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_261() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_262() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_263() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_264() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_265() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_266() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_267() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_268() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_269() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_270() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_271() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_272() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_273() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_274() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_275() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_276() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_277() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_278() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_279() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_280() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_281() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_282() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_283() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_284() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_285() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_286() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_287() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_288() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_289() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_290() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_291() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_292() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_293() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_294() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_295() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_296() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_297() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_298() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_299() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_300() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_301() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_302() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_303() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_304() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_305() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K.L", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_306() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_307() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_308() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_309() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_310() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_311() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_312() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_313() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_314() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_315() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_316() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_317() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_318() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_319() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_320() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_321() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_322() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_323() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_324() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_325() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_326() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_327() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_328() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_329() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_330() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_331() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_332() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_333() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_334() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_335() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_336() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_337() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_338() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_339() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_340() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_341() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_342() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_343() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_344() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_345() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_346() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_347() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_348() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_349() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_350() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_351() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_352() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_353() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_354() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_355() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_356() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_357() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_358() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_359() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_360() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_361() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_362() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_363() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_364() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_365() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_366() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_367() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_368() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_369() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_370() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_371() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_372() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_373() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_374() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_375() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_376() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_377() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_378() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_379() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_380() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_381() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_382() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_383() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_384() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_385() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_386() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_387() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_388() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_389() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_390() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_391() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_392() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_393() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_394() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_395() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_396() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_397() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_398() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_399() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_400() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_401() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_402() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_403() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_404() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_405() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_406() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_407() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_408() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_409() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_410() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_411() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_412() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_413() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_414() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_415() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_416() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_417() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_418() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_419() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_420() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_421() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_422() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_423() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_424() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_425() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K.L", "A.B.C.D.E.F.G.H.I.J.K.L");
}

#[test]
fn hiberella_auto_gen_test_426() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_427() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_428() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_429() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_430() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_431() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_432() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_433() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_434() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_435() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K.L.M");
}

#[test]
fn hiberella_auto_gen_test_436() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_437() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
    );
}

#[test]
fn hiberella_auto_gen_test_438() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_439() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_440() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_441() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_442() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_443() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_444() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_445() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_446() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K.L.M.N");
}

#[test]
fn hiberella_auto_gen_test_447() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_448() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_449() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_450() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
    );
}

#[test]
fn hiberella_auto_gen_test_451() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_452() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_453() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_454() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_455() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_456() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_457() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_458() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O");
}

#[test]
fn hiberella_auto_gen_test_459() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_460() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_461() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_462() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_463() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_464() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
    );
}

#[test]
fn hiberella_auto_gen_test_465() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_466() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_467() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_468() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_469() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_470() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_471() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P");
}

#[test]
fn hiberella_auto_gen_test_472() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_473() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_474() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_475() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_476() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_477() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_478() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_479() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
    );
}

#[test]
fn hiberella_auto_gen_test_480() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B", "A.B.C", vec![String::from("C")]);
}

#[test]
fn hiberella_auto_gen_test_481() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_auto_gen_test_482() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C", "A.B.C.D", vec![String::from("D")]);
}

#[test]
fn hiberella_auto_gen_test_483() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E",
        vec![String::from("C"), String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_484() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E",
        vec![String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_485() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", vec![String::from("E")]);
}

#[test]
fn hiberella_auto_gen_test_486() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_487() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F",
        vec![String::from("D"), String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_488() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F",
        vec![String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_489() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F", vec![String::from("F")]);
}

#[test]
fn hiberella_auto_gen_test_490() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_491() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_492() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G",
        vec![String::from("E"), String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_493() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_494() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G",
        vec![String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_495() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_496() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_497() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_498() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H",
        vec![String::from("F"), String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_499() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_500() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H",
        vec![String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_501() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_502() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_503() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_504() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_505() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("G"), String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_506() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_507() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_508() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_509() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_510() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_511() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_512() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_513() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("H"), String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_514() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_515() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_516() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_517() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_518() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_519() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_520() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_521() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_522() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("I"), String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_523() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_524() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_525() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_526() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_527() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_528() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_529() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_530() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_531() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_532() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("J"), String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_533() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_534() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_535() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_536() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_537() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_538() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_539() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_540() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_541() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_542() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_543() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("K"), String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_544() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_545() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_546() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_547() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_548() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_549() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_550() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_551() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_552() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_553() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_554() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_555() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("L"), String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_556() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_557() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_558() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_559() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_560() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_561() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_562() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_563() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_564() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_565() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_566() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_567() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_568() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("M"), String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_569() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_570() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_571() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_572() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_573() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_574() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_575() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_576() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_577() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_578() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_579() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_580() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_581() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_582() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("N"), String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_583() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_584() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_585() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B", "A.B.C", vec![String::from("C")]);
}

#[test]
fn hiberella_auto_gen_test_586() {
    const KEY_PARTITION_SIZE: usize = 6;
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
fn hiberella_auto_gen_test_587() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C", "A.B.C.D", vec![String::from("D")]);
}

#[test]
fn hiberella_auto_gen_test_588() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E",
        vec![String::from("C"), String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_589() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E",
        vec![String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_590() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", vec![String::from("E")]);
}

#[test]
fn hiberella_auto_gen_test_591() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_592() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F",
        vec![String::from("D"), String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_593() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F",
        vec![String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_594() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F", vec![String::from("F")]);
}

#[test]
fn hiberella_auto_gen_test_595() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_596() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_597() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G",
        vec![String::from("E"), String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_598() {
    const KEY_PARTITION_SIZE: usize = 6;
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
fn hiberella_auto_gen_test_599() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G",
        vec![String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_600() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_601() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_602() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_603() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H",
        vec![String::from("F"), String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_604() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_605() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H",
        vec![String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_606() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_607() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_608() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_609() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_610() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("G"), String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_611() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_612() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_613() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_614() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_615() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_616() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_617() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_618() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("H"), String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_619() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_620() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_621() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_622() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_623() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_624() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_625() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_626() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_627() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("I"), String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_628() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_629() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_630() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_631() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_632() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_633() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_634() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_635() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_636() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_637() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("J"), String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_638() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_639() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_640() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_641() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_642() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_643() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_644() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_645() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_646() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_647() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_648() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("K"), String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_649() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_650() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_651() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_652() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_653() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_654() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_655() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_656() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_657() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_658() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_659() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_660() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("L"), String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_661() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_662() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_663() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_664() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_665() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_666() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_667() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_668() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_669() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_670() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_671() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_672() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_673() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("M"), String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_674() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_675() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_676() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_677() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_678() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_679() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_680() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_681() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_682() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_683() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_684() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_685() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_686() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_687() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("N"), String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_688() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_689() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_690() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B", "A.B.C", vec![String::from("C")]);
}

#[test]
fn hiberella_auto_gen_test_691() {
    const KEY_PARTITION_SIZE: usize = 6;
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
fn hiberella_auto_gen_test_692() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C", "A.B.C.D", vec![String::from("D")]);
}

#[test]
fn hiberella_auto_gen_test_693() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E",
        vec![String::from("C"), String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_694() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E",
        vec![String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_695() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", vec![String::from("E")]);
}

#[test]
fn hiberella_auto_gen_test_696() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_697() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F",
        vec![String::from("D"), String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_698() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F",
        vec![String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_699() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F", vec![String::from("F")]);
}

#[test]
fn hiberella_auto_gen_test_700() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_701() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_702() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G",
        vec![String::from("E"), String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_703() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_704() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G",
        vec![String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_705() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_706() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_707() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_708() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H",
        vec![String::from("F"), String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_709() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_710() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H",
        vec![String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_711() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_712() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_713() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_714() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_715() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("G"), String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_716() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_717() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_718() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_719() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_720() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_721() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_722() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_723() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("H"), String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_724() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_725() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_726() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_727() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_728() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_729() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_730() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_731() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_732() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("I"), String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_733() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_734() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_735() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_736() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_737() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_738() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_739() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_740() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_741() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_742() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("J"), String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_743() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_744() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_745() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_746() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_747() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_748() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_749() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_750() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_751() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_752() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_753() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("K"), String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_754() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_755() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_756() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_757() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_758() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_759() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_760() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_761() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_762() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_763() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_764() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_765() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("L"), String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_766() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_767() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_768() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_769() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_770() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_771() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_772() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_773() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_774() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_775() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_776() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_777() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_778() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("M"), String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_779() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_780() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_781() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_782() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_783() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_784() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_785() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_786() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_787() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_788() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_789() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_790() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_791() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_792() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("N"), String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_793() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_794() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 3;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_795() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B", "A.B.C", vec![String::from("C")]);
}

#[test]
fn hiberella_auto_gen_test_796() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D",
        vec![String::from("C"), String::from("D")],
    );
}

#[test]
fn hiberella_auto_gen_test_797() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C", "A.B.C.D", vec![String::from("D")]);
}

#[test]
fn hiberella_auto_gen_test_798() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E",
        vec![String::from("C"), String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_799() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E",
        vec![String::from("D"), String::from("E")],
    );
}

#[test]
fn hiberella_auto_gen_test_800() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D", "A.B.C.D.E", vec![String::from("E")]);
}

#[test]
fn hiberella_auto_gen_test_801() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_802() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F",
        vec![String::from("D"), String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_803() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F",
        vec![String::from("E"), String::from("F")],
    );
}

#[test]
fn hiberella_auto_gen_test_804() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F", vec![String::from("F")]);
}

#[test]
fn hiberella_auto_gen_test_805() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_806() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_807() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G",
        vec![String::from("E"), String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_808() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G",
        vec![String::from("F"), String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_809() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G",
        vec![String::from("G")],
    );
}

#[test]
fn hiberella_auto_gen_test_810() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_811() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_812() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_813() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H",
        vec![String::from("F"), String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_814() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H",
        vec![String::from("G"), String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_815() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H",
        vec![String::from("H")],
    );
}

#[test]
fn hiberella_auto_gen_test_816() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_817() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_818() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_819() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_820() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("G"), String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_821() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("H"), String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_822() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I",
        vec![String::from("I")],
    );
}

#[test]
fn hiberella_auto_gen_test_823() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_824() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_825() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_826() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_827() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_828() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("H"), String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_829() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("I"), String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_830() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J",
        vec![String::from("J")],
    );
}

#[test]
fn hiberella_auto_gen_test_831() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_832() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_833() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_834() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_835() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_836() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_837() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("I"), String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_838() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("J"), String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_839() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K",
        vec![String::from("K")],
    );
}

#[test]
fn hiberella_auto_gen_test_840() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_841() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_842() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_843() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_844() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_845() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_846() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_847() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("J"), String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_848() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("K"), String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_849() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L",
        vec![String::from("L")],
    );
}

#[test]
fn hiberella_auto_gen_test_850() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_851() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_852() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_853() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_854() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_855() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_856() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_857() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_858() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("K"), String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_859() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("L"), String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_860() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        vec![String::from("M")],
    );
}

#[test]
fn hiberella_auto_gen_test_861() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_862() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_863() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_864() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_865() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_866() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_867() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_868() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_869() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_870() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("L"), String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_871() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("M"), String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_872() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        vec![String::from("N")],
    );
}

#[test]
fn hiberella_auto_gen_test_873() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_874() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_875() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_876() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_877() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_878() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_879() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_880() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_881() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_882() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_883() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("M"), String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_884() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("N"), String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_885() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        vec![String::from("O")],
    );
}

#[test]
fn hiberella_auto_gen_test_886() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("C"),
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_887() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("D"),
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_888() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("E"),
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_889() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("F"),
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_890() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("G"),
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_891() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("H"),
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_892() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("I"),
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_893() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("J"),
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_894() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("K"),
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_895() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("L"),
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_896() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![
            String::from("M"),
            String::from("N"),
            String::from("O"),
            String::from("P"),
        ],
    );
}

#[test]
fn hiberella_auto_gen_test_897() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("N"), String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_898() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("O"), String::from("P")],
    );
}

#[test]
fn hiberella_auto_gen_test_899() {
    const KEY_PARTITION_SIZE: usize = 6;
    const CT_PARTITION_SIZE: usize = 6;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_multi_delegate_ok(
        scheme,
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O",
        "A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P",
        vec![String::from("P")],
    );
}
