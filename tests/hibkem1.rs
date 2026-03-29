use rand::thread_rng;
use ibe_schemes::*;

#[test]
fn hibkem1_enc_dec_level_1() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 32;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..1].to_vec();
    let (usk, _) = hibkem.extract(&mut rng, &sk, &id_l);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..2].to_vec();
    let (usk, _) = hibkem.extract(&mut rng, &sk, &id_l);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_3() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..3].to_vec();
    let (usk, _) = hibkem.extract(&mut rng, &sk, &id_l);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..4].to_vec();
    let (usk, _) = hibkem.extract(&mut rng, &sk, &id_l);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_delegation_l1_to_l2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, &id_l1);
    let (usk2, _) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, &id_l1, id[1].clone());

    let id_l2 = id[0..2].to_vec();
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibkem.decrypt(&usk2, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_delegation_chained_l1_to_l4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, &id_l1);

    let id_l2 = id[0..2].to_vec();
    let (usk2, udk2) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, &id_l1, id[1].clone());

    let id_l3 = id[0..3].to_vec();
    let (usk3, udk3) = hibkem.delegate(&mut rng, &dk, &usk2, &udk2, &id_l2, id[2].clone());

    let (usk4, _) = hibkem.delegate(&mut rng, &dk, &usk3, &udk3, &id_l3, id[3].clone());

    let id_l4 = id[0..4].to_vec();
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l4);
    let k_dec = hibkem.decrypt(&usk4, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_extract_and_delegated_key_both_decrypt() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l2 = id[0..2].to_vec();

    let (usk_direct, _) = hibkem.extract(&mut rng, &sk, &id_l2);

    let id_l1 = id[0..1].to_vec();
    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, &id_l1);
    let (usk_delegated, _) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, &id_l1, id[1].clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);

    assert_eq!(k_enc, hibkem.decrypt(&usk_direct, &ct));
    assert_eq!(k_enc, hibkem.decrypt(&usk_delegated, &ct));
}

#[test]
fn hibkem1_wrong_identity_cannot_decrypt() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let (_, id_a) = generate_hierarchical_identity(max_levels, identity_len);

    let (_, id_b) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id_a[0..1].to_vec();
    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, &id_l1);

    let (usk2_a, _) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, &id_l1, id_a[1].clone());

    let id_wrong = vec![id_a[0].clone(), id_b[1].clone()];
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_wrong);
    let k_dec = hibkem.decrypt(&usk2_a, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_parent_cannot_decrypt_child_ciphertext() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let (usk1, _) = hibkem.extract(&mut rng, &sk, &id_l1);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibkem.decrypt(&usk1, &ct);

    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_wrong_depth_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let (usk, _) = hibkem.extract(&mut rng, &sk, &id_l1);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);

    let k_dec = hibkem.decrypt(&usk, &ct);

    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_encryption_randomness() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, _) = hibkem.setup(&mut rng);

    let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..2].to_vec();

    let (k1, ct1) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let (k2, ct2) = hibkem.encrypt(&mut rng, &pk, &id_l);

    assert_ne!(ct1.c0_g1, ct2.c0_g1);
    assert_ne!(k1, k2);
}
