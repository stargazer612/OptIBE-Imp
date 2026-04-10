mod common;
pub use common::*;

use ibe_schemes::standard::ibkem1::IBKEM1;

#[test]
fn ibkem1_auto_gen_test_1() {
    let k = 1;
    let gamma = 4;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "Cm", "Cm");
}

#[test]
fn ibkem1_auto_gen_test_2() {
    let k = 1;
    let gamma = 8;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "CP", "CP");
}

#[test]
fn ibkem1_auto_gen_test_3() {
    let k = 1;
    let gamma = 16;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "NR", "NR");
}

#[test]
fn ibkem1_auto_gen_test_4() {
    let k = 2;
    let gamma = 4;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "yq", "yq");
}

#[test]
fn ibkem1_auto_gen_test_5() {
    let k = 2;
    let gamma = 8;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "qu", "qu");
}

#[test]
fn ibkem1_auto_gen_test_6() {
    let k = 2;
    let gamma = 16;
    let scheme = IBKEM1::new(k, gamma);
    test_ibe_decrypt_ok(scheme, "1I", "1I");
}
