mod common;
pub use common::*;

use ibe_schemes::idealized::bb::BB;

#[test]
fn bb_auto_gen_test_1() {
    let scheme = BB::new();
    test_ibe_decrypt_ok(scheme, "KY", "KY");
}
