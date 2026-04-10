mod common;
pub use common::*;

use ibe_schemes::idealized::bf::BF;

#[test]
fn bf_auto_gen_test_1() {
    let scheme = BF::new();
    test_ibe_decrypt_ok(scheme, "Dt", "Dt");
}
