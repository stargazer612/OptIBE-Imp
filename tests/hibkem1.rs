use rand::{Rng, thread_rng};

use ibe_schemes::*;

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
fn hibkem1_enc_dec_level_1() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(1, 5);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_3() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(3, 5);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_enc_dec_level_4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(4, 5);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_delegation_l1_to_l2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[..1]);
    let id_l2 = Vec::from(&id[..2]);

    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, id_l1.clone());
    let (usk2, _) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, id_l1, id[1].clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_l2);
    let k_dec = hibkem.decrypt(&usk2, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_delegation_chained_l1_to_l4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(4, 10);
    let id_l1 = Vec::from(&id[..1]);
    let id_l2 = Vec::from(&id[..2]);
    let id_l3 = Vec::from(&id[..3]);
    let id_l4 = Vec::from(&id[..4]);

    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, id_l1.clone());
    let (usk2, udk2) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, id_l1, id[1].clone());
    let (usk3, udk3) = hibkem.delegate(&mut rng, &dk, &usk2, &udk2, id_l2, id[2].clone());
    let (usk4, _) = hibkem.delegate(&mut rng, &dk, &usk3, &udk3, id_l3, id[3].clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_l4);
    let k_dec = hibkem.decrypt(&usk4, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem1_extract_and_delegated_key_both_decrypt() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 128;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[..1]);
    let id_l2 = Vec::from(&id[..2]);

    let (usk_direct, _) = hibkem.extract(&mut rng, &sk, id_l2.clone());

    let (usk1, udk1) = hibkem.extract(&mut rng, &sk, id_l1.clone());
    let (usk_delegated, _) = hibkem.delegate(&mut rng, &dk, &usk1, &udk1, id_l1, id[1].clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_l2);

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
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id_a = rand_hierarchy(3, 5);
    let id_b = rand_hierarchy(3, 6);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id_a);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_b);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_child_cannot_decrypt_parent_ciphertext() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 128;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(3, 5);
    let id_parent = Vec::from(&id[0..2]);
    let (usk, _) = hibkem.extract(&mut rng, &sk, id);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_parent);
    let k_dec = hibkem.decrypt(&usk, &ct);

    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_wrong_depth_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 128;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let (usk, _) = hibkem.extract(&mut rng, &sk, id_l1);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, id_l2);

    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem1_encryption_randomness() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 128;

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (pk, _, _) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let (k1, ct1) = hibkem.encrypt(&mut rng, &pk, id.clone());
    let (k2, ct2) = hibkem.encrypt(&mut rng, &pk, id);

    assert_ne!(ct1.c0_g1, ct2.c0_g1);
    assert_ne!(k1, k2);
}
