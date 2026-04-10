use rand::{Rng, thread_rng};

use ibe_schemes::standard::affine_mac_levels1::*;

fn rand_string(len: usize) -> String {
    let mut rng = thread_rng();
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())] as char)
        .collect()
}

fn rand_hierarchy(depth: usize, id_len: usize) -> Vec<String> {
    (0..depth).map(|_| rand_string(id_len)).collect()
}

#[test]
fn affine_mac_levels1_single_level_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, 5);
    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    let check = mac.verify(&sk, msgs, &tag);
    assert!(check);
}

#[test]
fn affine_mac_levels1_single_level_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, 5);
    let tag = mac.tag(&mut rng, &sk, msgs);

    let wrong_msgs = rand_hierarchy(1, 6);
    let check = mac.verify(&sk, wrong_msgs, &tag);
    assert!(!check);
}

#[test]
fn affine_mac_levels1_max_depth_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(3, 5);
    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    let check = mac.verify(&sk, msgs, &tag);
    assert!(check);
}

#[test]
#[should_panic(expected = "Invalid depth p")]
fn affine_mac_levels1_max_depth_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(4, 5);
    mac.tag(&mut rng, &sk, msgs);
}

#[test]
fn affine_mac_levels1_hierarchy_mismatch_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(2, 10);
    let tag = mac.tag(&mut rng, &sk, msgs.clone());

    let wrong_msgs = Vec::from(&msgs[..1]);
    let check = mac.verify(&sk, wrong_msgs, &tag);
    assert!(!check);
}

#[test]
fn affine_mac_levels1_longer_identity_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, 200);
    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    let check = mac.verify(&sk, msgs, &tag);
    assert!(check);
}

#[test]
fn affine_mac_levels1_prefix_mismatch_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(3, 10);
    let msgs_prefix = Vec::from(&msgs[..2]);

    let tag = mac.tag(&mut rng, &sk, msgs_prefix);

    assert!(!mac.verify(&sk, msgs, &tag));
}

#[test]
fn affine_mac_levels1_randomness_check() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 2;
    let identity_len = 128;
    let mac = AffineMacLevels1::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, 10);
    let tag1 = mac.tag(&mut rng, &sk, msgs.clone());
    let tag2 = mac.tag(&mut rng, &sk, msgs.clone());

    assert!(mac.verify(&sk, msgs.clone(), &tag1));
    assert!(mac.verify(&sk, msgs, &tag2));
    assert_ne!(tag1.t_g2[0], tag2.t_g2[0]);
    assert_ne!(tag1.u_g2[0], tag2.u_g2[0]);
}
