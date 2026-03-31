use rand::{Rng, thread_rng};

use ibe_schemes::HIBEScheme;
use ibe_schemes::hibkem1::*;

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
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(1, 5);
    let usk = hibkem.keygen(&mut rng, &msk, id.clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_enc_dec_level_2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let usk = hibkem.keygen(&mut rng, &msk, id.clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_enc_dec_level_3() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(3, 5);
    let usk = hibkem.keygen(&mut rng, &msk, id.clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_enc_dec_level_4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(4, 5);
    let usk = hibkem.keygen(&mut rng, &msk, id.clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_delegation_l1_to_l2() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[..1]);
    let id_l2 = Vec::from(&id[..2]);

    let usk1 = hibkem.keygen(&mut rng, &msk, id_l1.clone());
    let usk2 = hibkem.delegate(&mut rng, &mpk, &usk1, id[1].clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_l2);
    let k_dec = hibkem.decrypt(&usk2, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_delegation_chained_l1_to_l4() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(4, 10);
    let id_l1 = Vec::from(&id[..1]);
    let id_l4 = Vec::from(&id[..4]);

    let usk1 = hibkem.keygen(&mut rng, &msk, id_l1.clone());
    let usk2 = hibkem.delegate(&mut rng, &mpk, &usk1, id[1].clone());
    let usk3 = hibkem.delegate(&mut rng, &mpk, &usk2, id[2].clone());
    let usk4 = hibkem.delegate(&mut rng, &mpk, &usk3, id[3].clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_l4);
    let k_dec = hibkem.decrypt(&usk4, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_keygen_and_delegated_key_both_decrypt() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8; // for faster testing (use 128/256 for actual security)
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[..1]);
    let id_l2 = Vec::from(&id[..2]);

    let usk_direct = hibkem.keygen(&mut rng, &msk, id_l2.clone());

    let usk1 = hibkem.keygen(&mut rng, &msk, id_l1.clone());
    let usk_delegated = hibkem.delegate(&mut rng, &mpk, &usk1, id[1].clone());

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_l2);

    let k_dec_direct = hibkem.decrypt(&usk_direct, &ct);
    let k_dec_delegated = hibkem.decrypt(&usk_delegated, &ct);

    assert!(k_dec_direct.is_some_and(|k| k == k_enc));
    assert!(k_dec_delegated.is_some_and(|k| k == k_enc));
}

#[test]
fn hibkem1_wrong_identity_cannot_decrypt() {
    let mut rng = thread_rng();
    let k: usize = 2;
    let max_levels: usize = 4;
    let identity_len: usize = 8;
    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id_a = rand_hierarchy(3, 5);
    let id_b = rand_hierarchy(3, 6);
    let usk = hibkem.keygen(&mut rng, &msk, id_a);

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_b);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_ne!(k_enc, k_dec.unwrap());
}

#[test]
fn hibkem1_child_cannot_decrypt_parent_ciphertext() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8; // for faster testing (use 128/256 for actual security)

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(3, 5);
    let id_parent = Vec::from(&id[0..2]);
    let usk = hibkem.keygen(&mut rng, &msk, id);

    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_parent);
    let k_dec = hibkem.decrypt(&usk, &ct);

    assert_ne!(k_enc, k_dec.unwrap());
}

#[test]
fn hibkem1_wrong_depth_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8; // for faster testing (use 128/256 for actual security)

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (msk, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let usk = hibkem.keygen(&mut rng, &msk, id_l1);
    let (ct, k_enc) = hibkem.encrypt(&mut rng, &mpk, id_l2);

    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_ne!(k_enc, k_dec.unwrap());
}

#[test]
fn hibkem1_encryption_randomness() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8; // for faster testing (use 128/256 for actual security)

    let hibkem = HIBKEM1::new(k, max_levels, identity_len);
    let (_, mpk) = hibkem.setup(&mut rng);

    let id = rand_hierarchy(2, 5);
    let (ct1, k1) = hibkem.encrypt(&mut rng, &mpk, id.clone());
    let (ct2, k2) = hibkem.encrypt(&mut rng, &mpk, id);

    assert_ne!(ct1.c0_g1, ct2.c0_g1);
    assert_ne!(k1, k2);
}
