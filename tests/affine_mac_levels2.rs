use ibe_schemes::_excluded::affine_mac_levels2::*;
use rand::thread_rng;

fn generate_random_message_bits(num_bits: usize) -> Vec<u8> {
    assert!(num_bits % 8 == 0, "num_bits must be divisible by 8");
    let num_bytes = num_bits / 8;
    (0..num_bytes).map(|_| rand::random::<u8>()).collect()
}

#[test]
fn affine_mac_levels2_single_level_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![generate_random_message_bits(identity_len)];
    let tag = mac.tag(&mut rng, &sk, &messages);
    let check = mac.verify(&sk, &messages, &tag);
    assert!(check);
}

#[test]
fn affine_mac_levels2_single_level_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![generate_random_message_bits(identity_len)];
    let tag = mac.tag(&mut rng, &sk, &messages);

    let wrong_messages = vec![generate_random_message_bits(identity_len)];
    let check = mac.verify(&sk, &wrong_messages, &tag);
    assert!(!check);
}

#[test]
fn affine_mac_levels2_max_depth_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
    ];
    let tag = mac.tag(&mut rng, &sk, &messages);
    let check = mac.verify(&sk, &messages, &tag);
    assert!(check);
}

#[test]
#[should_panic(expected = "Invalid depth p")]
fn affine_mac_levels2_max_depth_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
    ];

    mac.tag(&mut rng, &sk, &messages);
}

#[test]
fn affine_mac_levels2_hierarchy_mismatch_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![
        generate_random_message_bits(identity_len),
        generate_random_message_bits(identity_len),
    ];
    let tag = mac.tag(&mut rng, &sk, &messages);

    let wrong_messages = vec![messages[0].clone()];
    let check = mac.verify(&sk, &wrong_messages, &tag);
    assert!(!check);
}

#[test]
fn affine_mac_levels2_longer_identity_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 128;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![generate_random_message_bits(identity_len)];
    let tag = mac.tag(&mut rng, &sk, &messages);
    assert!(mac.verify(&sk, &messages, &tag));
}

#[test]
fn affine_mac_levels2_prefix_mismatch_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 3;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let id1 = generate_random_message_bits(identity_len);
    let id2 = generate_random_message_bits(identity_len);
    let id3 = generate_random_message_bits(identity_len);

    let messages_2 = vec![id1.clone(), id2.clone()];
    let messages_3 = vec![id1.clone(), id2.clone(), id3.clone()];

    let tag_2 = mac.tag(&mut rng, &sk, &messages_2);

    assert!(!mac.verify(&sk, &messages_3, &tag_2));
}

#[test]
fn affine_mac_levels2_randomness_check() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 2;
    let identity_len = 8;
    let mac = AffineMacLevels2::new(k, max_levels, identity_len);
    let sk = mac.gen_mac(&mut rng);

    let messages = vec![generate_random_message_bits(identity_len)];
    let tag1 = mac.tag(&mut rng, &sk, &messages);
    let tag2 = mac.tag(&mut rng, &sk, &messages);

    assert!(mac.verify(&sk, &messages, &tag1));
    assert!(mac.verify(&sk, &messages, &tag2));
    assert_ne!(tag1.t_g2[0], tag2.t_g2[0]);
    assert_ne!(tag1.u_g2[0], tag2.u_g2[0]);
}
