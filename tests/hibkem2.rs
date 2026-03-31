use bit_vec::BitVec;
use rand::{Rng, thread_rng};

use ibe_schemes::_excluded::hibkem2::*;
use ibe_schemes::blake3::Blake3;

fn blake3_hash_to_bits(input: &[u8], num_bits: usize) -> BitVec {
    assert!(num_bits <= 256);
    let hash_bytes = Blake3::default().hash(input);
    let mut bits = BitVec::from_bytes(&hash_bytes);
    bits.truncate(num_bits);
    bits
}

fn generate_id(bits: usize) -> Vec<u8> {
    let str = rand_string(bits.div_ceil(8));
    let hash_bits = blake3_hash_to_bits(&str.as_bytes(), bits);
    hash_bits.to_bytes()
}

fn generate_hierarchical_identity(levels: usize, bits_per_level: usize) -> Vec<Vec<u8>> {
    assert!(bits_per_level <= 256);
    (0..levels).map(|_| generate_id(bits_per_level)).collect()
}

fn rand_string(len: usize) -> String {
    let mut rng = thread_rng();
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())] as char)
        .collect()
}

#[test]
fn hibkem2_enc_dec_level_1() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let usk = hibkem.extract(&mut rng, &sk, &id_l1);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l1);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_enc_dec_level_2() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l2 = id[0..2].to_vec();
    let usk = hibkem.extract(&mut rng, &sk, &id_l2);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_enc_dec_level_3() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l3 = id[0..3].to_vec();
    let usk = hibkem.extract(&mut rng, &sk, &id_l3);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l3);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_enc_dec_level_4() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..4].to_vec();
    let usk = hibkem.extract(&mut rng, &sk, &id_l);
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let k_dec = hibkem.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_delegation_l1_to_l2() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let usk1 = hibkem.extract(&mut rng, &sk, &id_l1);
    let usk2 = hibkem.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let id_l2 = id[0..2].to_vec();
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibkem.decrypt(&usk2, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_delegation_chained_l1_to_l4() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let usk1 = hibkem.extract(&mut rng, &sk, &id_l1);

    let id_l2 = id[0..2].to_vec();
    let usk2 = hibkem.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let id_l3 = id[0..3].to_vec();
    let usk3 = hibkem.delegate(&mut rng, &dk, &usk2, &id_l2, id[2].clone());

    let usk4 = hibkem.delegate(&mut rng, &dk, &usk3, &id_l3, id[3].clone());

    let id_l4 = id[0..4].to_vec();
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l4);
    let k_dec = hibkem.decrypt(&usk4, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn hibkem2_extract_and_delegated_key_both_decrypt() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, dk, sk) = hibkem.setup(&mut rng);
    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l2 = id[0..2].to_vec();

    let usk_direct = hibkem.extract(&mut rng, &sk, &id_l2);

    let id_l1 = id[0..1].to_vec();
    let usk1 = hibkem.extract(&mut rng, &sk, &id_l1);
    let usk_delegated = hibkem.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    assert_eq!(k_enc, hibkem.decrypt(&usk_direct, &ct));
    assert_eq!(k_enc, hibkem.decrypt(&usk_delegated, &ct));
}

#[test]
fn hibkem2_wrong_identity_cannot_decrypt() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;
    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _dk, sk) = hibkem.setup(&mut rng);
    let id_a = generate_hierarchical_identity(max_levels, identity_len);
    let id_b = generate_hierarchical_identity(max_levels, identity_len);

    let id_l2_a = id_a[0..2].to_vec();
    let usk_a = hibkem.extract(&mut rng, &sk, &id_l2_a);

    let id_wrong = vec![id_a[0].clone(), id_b[1].clone()];
    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_wrong);
    let k_dec = hibkem.decrypt(&usk_a, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
#[should_panic]
fn hibkem2_parent_cannot_decrypt_child_ciphertext() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let usk1 = hibkem.extract(&mut rng, &sk, &id_l1);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibkem.decrypt(&usk1, &ct);

    assert_ne!(k_enc, k_dec);
}

#[test]
#[should_panic]
fn hibkem2_wrong_depth_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _, sk) = hibkem.setup(&mut rng);

    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let usk = hibkem.extract(&mut rng, &sk, &id_l1);

    let (k_enc, ct) = hibkem.encrypt(&mut rng, &pk, &id_l2);

    let k_dec = hibkem.decrypt(&usk, &ct);

    assert_ne!(k_enc, k_dec);
}

#[test]
fn hibkem2_encryption_randomness() {
    let mut rng = thread_rng();
    let k = 2;
    let max_levels = 4;
    let identity_len = 8;

    let hibkem = HIBKEM2::new(k, max_levels, identity_len);
    let (pk, _, _) = hibkem.setup(&mut rng);

    let id = generate_hierarchical_identity(max_levels, identity_len);

    let id_l = id[0..2].to_vec();

    let (k1, ct1) = hibkem.encrypt(&mut rng, &pk, &id_l);
    let (k2, ct2) = hibkem.encrypt(&mut rng, &pk, &id_l);

    assert_ne!(ct1.c0_g1, ct2.c0_g1);
    assert_ne!(k1, k2);
}
