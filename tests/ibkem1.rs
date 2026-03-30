mod common;
pub use common::*;

use ibe_schemes::IBKEM1;

#[test]
fn test_ibkem1_ok() {
    let k = 2;
    let msg_len = 128;
    let scheme = IBKEM1::new(k, msg_len);
    test_ibe_decrypt_ok(scheme, "ABCDEFG", "ABCDEFG");
}

#[test]
fn test_ibkem1_fail() {
    let k = 2;
    let msg_len = 128;
    let scheme = IBKEM1::new(k, msg_len);
    test_ibe_decrypt_fail(scheme, "ABCDEF", "ABCDEFG");
}
