use ibe_schemes::HIBEScheme;
use ibe_schemes::standard::unbounded_hibe::*;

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
fn unbounded_hibe_enc_dec_level_1_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(1, gamma);
    let usk = hibe.keygen(&mut rng, &sk, id.clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&pk, &usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_enc_dec_level_2_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let usk = hibe.keygen(&mut rng, &sk, id.clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&pk, &usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_enc_dec_level_3_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(3, gamma);
    let usk = hibe.keygen(&mut rng, &sk, id.clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&pk, &usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_enc_dec_level_4_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let usk = hibe.keygen(&mut rng, &sk, id.clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&pk, &usk, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_delegation_l1_to_l2_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let usk1 = hibe.keygen(&mut rng, &sk, id_l1.clone());
    let usk2 = hibe.delegate(&mut rng, &pk, &usk1, id[1].clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id_l2);
    let k_dec = hibe.decrypt(&pk, &usk2, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_delegation_chained_l1_to_l4_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l4 = Vec::from(&id[0..4]);

    let usk1 = hibe.keygen(&mut rng, &sk, id_l1.clone());
    let usk2 = hibe.delegate(&mut rng, &pk, &usk1, id[1].clone());
    let usk3 = hibe.delegate(&mut rng, &pk, &usk2, id[2].clone());
    let usk4 = hibe.delegate(&mut rng, &pk, &usk3, id[3].clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id_l4);
    let k_dec = hibe.decrypt(&pk, &usk4, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_keygen_and_delegated_key_both_decrypt_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);
    let id = rand_hierarchy(4, gamma);

    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let usk_direct = hibe.keygen(&mut rng, &sk, id_l2.clone());

    let usk1 = hibe.keygen(&mut rng, &sk, id_l1.clone());
    let usk_delegated = hibe.delegate(&mut rng, &pk, &usk1, id[1].clone());

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id_l2);
    let k_dec_direct = hibe.decrypt(&pk, &usk_direct, &ct);
    let k_dec_delegated = hibe.decrypt(&pk, &usk_delegated, &ct);
    assert!(k_dec_direct.is_some_and(|k| k == k_enc));
    assert!(k_dec_delegated.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_rerand_preserves_decryption_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let id_l2 = Vec::from(&id[0..2]);

    let usk = hibe.keygen(&mut rng, &sk, id_l2.clone());
    let usk_rerand = hibe.rerand_usk(&mut rng, &pk, id_l2.clone(), usk);

    let (ct, k_enc) = hibe.encrypt(&mut rng, &pk, id_l2.clone());
    let k_dec = hibe.decrypt(&pk, &usk_rerand, &ct);
    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn unbounded_hibe_wrong_identity_cannot_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id_a = rand_hierarchy(4, gamma);
    let id_b = rand_hierarchy(4, gamma - 1);
    let usk_a = hibe.keygen(&mut rng, &sk, id_a);

    let (ct, _) = hibe.encrypt(&mut rng, &pk, id_b);
    let k_dec = hibe.decrypt(&pk, &usk_a, &ct);
    assert!(k_dec.is_none());
}

#[test]
fn unbounded_hibe_child_cannot_decrypt_parent_ciphertext_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (sk, pk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let id_parent = Vec::from(&id[0..1]);
    let id_child = Vec::from(&id[0..2]);

    let usk_child = hibe.keygen(&mut rng, &sk, id_child);

    let (ct, _) = hibe.encrypt(&mut rng, &pk, id_parent);
    let k_dec = hibe.decrypt(&pk, &usk_child, &ct);
    assert!(k_dec.is_none());
}
