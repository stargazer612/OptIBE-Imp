use rand::{Rng, thread_rng};

use ibe_schemes::standard::affine_mac::AffineMAC;

fn rand_string(len: usize) -> String {
    let mut rng = thread_rng();
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())] as char)
        .collect()
}

#[test]
fn affine_mac_small_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let mac = AffineMAC::new(k, msg_len);
    let sk = mac.gen_mac(&mut rng);

    let msg = String::from("ABC");
    let tag = mac.tag(&mut rng, &sk, msg.clone());
    let check = mac.verify(&sk, msg, &tag);
    assert!(check);
}

#[test]
fn affine_mac_small_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let mac = AffineMAC::new(k, msg_len);
    let sk = mac.gen_mac(&mut rng);

    let tag = mac.tag(&mut rng, &sk, String::from("ABC"));
    let check = mac.verify(&sk, String::from("abc"), &tag);
    assert!(!check);
}

#[test]
fn affine_mac_large_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let mac = AffineMAC::new(k, msg_len);
    let sk = mac.gen_mac(&mut rng);

    let msg = rand_string(100);
    let tag = mac.tag(&mut rng, &sk, msg.clone());
    let check = mac.verify(&sk, msg, &tag);
    assert!(check);
}

#[test]
fn affine_mac_large_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let mac = AffineMAC::new(k, msg_len);
    let sk = mac.gen_mac(&mut rng);

    let msg = rand_string(100);
    let tag = mac.tag(&mut rng, &sk, msg);
    let new_msg = rand_string(101);
    let check = mac.verify(&sk, new_msg, &tag);
    assert!(!check);
}
