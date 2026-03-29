use rand::thread_rng;
use ibe_schemes::*;

#[test]
fn unbounded_affine_mac_simple_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);
    let m = vec![generate_random_message_bits(32)];

    let tag = mac.tag(&mut rng, &sk, &m);
    assert!(mac.verify(&mut rng, &sk, &m, &tag));
}

#[test]
fn unbounded_affine_mac_correctness_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let p = 3;
    let mut m = Vec::new();

    for _ in 0..p {
        m.push(generate_random_message_bits(gamma));
    }
    let tag = mac.tag(&mut rng, &sk, &m);
    assert!(mac.verify(&mut rng, &sk, &m, &tag));
}

#[test]
fn unbounded_affine_mac_test_multiple_depths_ok() {
    let mut rng = thread_rng();
    let k = 4;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    for depth in 1..5 {
        let mut m = Vec::new();
        for _ in 0..depth {
            m.push(generate_random_message_bits(gamma));
        }
        let tag = mac.tag(&mut rng, &sk, &m);
        assert!(mac.verify(&mut rng, &sk, &m, &tag));
    }
}

#[test]
fn unbounded_affine_mac_wrong_message_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let m = vec![generate_random_message_bits(gamma)];
    let tag = mac.tag(&mut rng, &sk, &m);

    let m_wrong = vec![generate_random_message_bits(gamma)];
    assert!(!mac.verify(&mut rng, &sk, &m_wrong, &tag));
}

#[test]
fn unbounded_affine_mac_hierarchy_mismatch_shorter_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let id1 = generate_random_message_bits(gamma);
    let id2 = generate_random_message_bits(gamma);

    let tag = mac.tag(&mut rng, &sk, &[id1.clone(), id2.clone()]);
    assert!(!mac.verify(&mut rng, &sk, &[id1.clone()], &tag));
}

#[test]
fn unbounded_affine_mac_hierarchy_mismatch_longer_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let id1 = generate_random_message_bits(gamma);
    let id2 = generate_random_message_bits(gamma);
    let id3 = generate_random_message_bits(gamma);

    let tag = mac.tag(&mut rng, &sk, &[id1.clone()]);
    assert!(!mac.verify(&mut rng, &sk, &[id1, id2, id3], &tag));
}

#[test]
fn unbounded_affine_mac_wrong_key_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk1 = mac.gen_mac(&mut rng);
    let sk2 = mac.gen_mac(&mut rng);

    let m = vec![generate_random_message_bits(gamma)];
    let tag = mac.tag(&mut rng, &sk1, &m);
    assert!(!mac.verify(&mut rng, &sk2, &m, &tag));
}

#[test]
fn unbounded_affine_mac_randomness_check_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let m = vec![generate_random_message_bits(gamma)];
    let tag1 = mac.tag(&mut rng, &sk, &m);
    let tag2 = mac.tag(&mut rng, &sk, &m);

    assert!(mac.verify(&mut rng, &sk, &m, &tag1));
    assert!(mac.verify(&mut rng, &sk, &m, &tag2));
    assert_ne!(tag1.t_g2[0], tag2.t_g2[0]);
    assert_ne!(tag1.t_tilde_g2[0], tag2.t_tilde_g2[0]);
    assert_ne!(tag1.u_g2[0], tag2.u_g2[0]);
}

#[test]
fn unbounded_affine_mac_larger_gamma_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);
    let sk = mac.gen_mac(&mut rng);

    let m = vec![
        generate_random_message_bits(gamma),
        generate_random_message_bits(gamma),
    ];
    let tag = mac.tag(&mut rng, &sk, &m);
    assert!(mac.verify(&mut rng, &sk, &m, &tag));
}
