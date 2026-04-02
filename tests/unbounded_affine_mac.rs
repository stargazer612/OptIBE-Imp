use ibe_schemes::standard::unbounded_affine_mac::*;
use rand::{Rng, thread_rng};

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
fn unbounded_affine_mac_simple_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);
    let msgs = rand_hierarchy(1, 32);

    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    assert!(mac.verify(&mut rng, &sk, msgs, &tag));
}

#[test]
fn unbounded_affine_mac_correctness_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(3, gamma);

    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    assert!(mac.verify(&mut rng, &sk, msgs, &tag));
}

#[test]
fn unbounded_affine_mac_test_multiple_depths_ok() {
    let mut rng = thread_rng();
    let k = 4;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    for depth in 1..5 {
        let msgs = rand_hierarchy(depth, gamma);
        let tag = mac.tag(&mut rng, &sk, msgs.clone());
        assert!(mac.verify(&mut rng, &sk, msgs, &tag));
    }
}

#[test]
fn unbounded_affine_mac_wrong_message_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, gamma);
    let tag = mac.tag(&mut rng, &sk, msgs);

    let msgs_wrong = rand_hierarchy(1, gamma - 1);
    assert!(!mac.verify(&mut rng, &sk, msgs_wrong, &tag));
}

#[test]
fn unbounded_affine_mac_hierarchy_mismatch_shorter_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(2, gamma);
    let prefix = Vec::from(&msgs[0..1]);

    let tag = mac.tag(&mut rng, &sk, msgs);
    assert!(!mac.verify(&mut rng, &sk, prefix, &tag));
}

#[test]
fn unbounded_affine_mac_hierarchy_mismatch_longer_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(3, gamma);
    let prefix = Vec::from(&msgs[0..1]);

    let tag = mac.tag(&mut rng, &sk, prefix);
    assert!(!mac.verify(&mut rng, &sk, msgs, &tag));
}

#[test]
fn unbounded_affine_mac_wrong_key_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk1 = mac.gen_mac(&mut rng);
    let sk2 = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, gamma);
    let tag = mac.tag(&mut rng, &sk1, msgs.clone());
    assert!(!mac.verify(&mut rng, &sk2, msgs, &tag));
}

#[test]
fn unbounded_affine_mac_randomness_check_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(1, gamma);
    let tag1 = mac.tag(&mut rng, &sk, msgs.clone());
    let tag2 = mac.tag(&mut rng, &sk, msgs.clone());

    assert!(mac.verify(&mut rng, &sk, msgs.clone(), &tag1));
    assert!(mac.verify(&mut rng, &sk, msgs, &tag2));
    assert_ne!(tag1.t_g2[[0, 0]], tag2.t_g2[[0, 0]]);
    assert_ne!(tag1.t_tilde_g2[[0, 0]], tag2.t_tilde_g2[[0, 0]]);
    assert_ne!(tag1.u_g2[[0, 0]], tag2.u_g2[[0, 0]]);
}

#[test]
fn unbounded_affine_mac_larger_gamma_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let msgs = rand_hierarchy(2, gamma);
    let tag = mac.tag(&mut rng, &sk, msgs.clone());
    assert!(mac.verify(&mut rng, &sk, msgs, &tag));
}
