mod common;
pub use common::*;

use ibe_schemes::standard::ibkem1::IBKEM1;

#[test]
fn ibkem1_auto_gen_test_1() {
   let k = 1;
   let gamma = 1;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "Gg", "Gg");
}

#[test]
fn ibkem1_auto_gen_test_2() {
   let k = 1;
   let gamma = 4;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "ju", "ju");
}

#[test]
fn ibkem1_auto_gen_test_3() {
   let k = 1;
   let gamma = 128;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "MP", "MP");
}

#[test]
fn ibkem1_auto_gen_test_4() {
   let k = 1;
   let gamma = 256;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "4m", "4m");
}

#[test]
fn ibkem1_auto_gen_test_5() {
   let k = 2;
   let gamma = 1;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "7n", "7n");
}

#[test]
fn ibkem1_auto_gen_test_6() {
   let k = 2;
   let gamma = 4;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "Oi", "Oi");
}

#[test]
fn ibkem1_auto_gen_test_7() {
   let k = 2;
   let gamma = 128;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "25", "25");
}

#[test]
fn ibkem1_auto_gen_test_8() {
   let k = 2;
   let gamma = 256;
   let scheme = IBKEM1::new(k, gamma);
   test_ibe_decrypt_ok(scheme, "rb", "rb");
}

