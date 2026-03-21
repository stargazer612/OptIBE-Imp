use ibe_schemes::*;

#[test]
fn unbounded_affine_mac_simple_ok() {
    let mac = UnboundedAffineMAC::new(2, 32);
    let sk = mac.gen_mac();

    let m = vec![generate_random_message_bits(32)];

    let tag = mac.tag(&sk, &m);

    assert!(mac.verify(&sk, &m, &tag));
}

#[test]
fn unbounded_affine_mac_correctness_ok() {
    let k = 4;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);

    let sk = mac.gen_mac();

    let p = 3;
    let mut m = Vec::new();

    for _ in 0..p {
        m.push(generate_random_message_bits(gamma)); 
    }

    let tag = mac.tag(&sk, &m);

    assert!(mac.verify(&sk, &m, &tag));
}

#[test]
fn unbounded_affine_mac_on_modified_message_fail() {
    let k = 4;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);

    let sk = mac.gen_mac();

    let mut m = vec![
        generate_random_message_bits(gamma),
        generate_random_message_bits(gamma),
    ];

    let tag = mac.tag(&sk, &m);

    m[0][0] ^= 1;

    assert!(!mac.verify(&sk, &m, &tag));
}

#[test]
fn unbounded_affine_mac_test_multiple_depths_ok() {
    let k = 4;
    let gamma = 128;
    let mac = UnboundedAffineMAC::new(k, gamma);

    let sk = mac.gen_mac();

    for depth in 1..5 {
        let mut m = Vec::new();

        for _ in 0..depth {
            m.push(generate_random_message_bits(gamma));
        }

        let tag = mac.tag(&sk, &m);

        assert!(mac.verify(&sk, &m, &tag));
    }
}
