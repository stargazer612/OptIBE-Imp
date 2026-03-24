mod common;
pub use common::*;

use ibe_schemes::pes::hiberella::Hiberella;

#[test]
fn hiberella_auto_gen_test_1() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_2() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_3() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_4() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_5() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_6() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_7() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_8() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_9() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_10() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_11() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_12() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_13() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_14() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_15() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_16() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_17() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_18() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_19() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_20() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_21() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_22() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_23() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_24() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_25() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_26() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_27() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_28() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_29() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_30() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_31() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_32() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_33() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_34() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_35() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_36() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_37() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_38() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_39() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_40() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_41() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_42() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_43() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_44() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_45() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_46() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_47() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_48() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_49() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_50() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_51() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_52() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_53() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_54() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_55() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 1;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_56() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_57() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_58() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_59() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_60() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_61() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_62() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_63() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_64() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_65() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_66() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_67() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_68() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_69() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_70() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_71() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_72() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_73() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_74() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_75() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_76() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_77() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_78() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_79() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_80() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_81() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_82() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_83() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_84() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_85() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_86() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_87() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_88() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_89() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_90() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_91() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_92() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_93() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_94() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_95() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_96() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_97() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_98() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_99() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_100() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_101() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_102() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_103() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_104() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_105() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_106() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_107() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_108() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_109() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_110() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 2;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_111() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B");
}

#[test]
fn hiberella_auto_gen_test_112() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_113() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C");
}

#[test]
fn hiberella_auto_gen_test_114() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_115() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_116() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D");
}

#[test]
fn hiberella_auto_gen_test_117() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_118() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_119() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_120() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E");
}

#[test]
fn hiberella_auto_gen_test_121() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_122() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_123() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_124() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_125() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F");
}

#[test]
fn hiberella_auto_gen_test_126() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_127() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_128() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_129() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_130() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_131() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G");
}

#[test]
fn hiberella_auto_gen_test_132() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_133() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_134() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_135() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_136() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_137() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_138() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H");
}

#[test]
fn hiberella_auto_gen_test_139() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_140() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_141() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_142() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_143() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_144() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_145() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_146() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I");
}

#[test]
fn hiberella_auto_gen_test_147() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_148() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_149() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_150() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_151() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_152() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_153() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_154() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_155() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J");
}

#[test]
fn hiberella_auto_gen_test_156() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_157() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_158() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_159() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_160() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_161() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_162() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_163() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_164() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J", "A.B.C.D.E.F.G.H.I.J.K");
}

#[test]
fn hiberella_auto_gen_test_165() {
    const KEY_PARTITION_SIZE: usize = 4;
    const CT_PARTITION_SIZE: usize = 4;
    let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
    test_hibe_decrypt_ok(scheme, "A.B.C.D.E.F.G.H.I.J.K", "A.B.C.D.E.F.G.H.I.J.K");
}

