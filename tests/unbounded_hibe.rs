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
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(1, gamma);
    let usk = hibe.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_enc_dec_level_2_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let usk = hibe.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_enc_dec_level_3_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(3, gamma);
    let usk = hibe.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_enc_dec_level_4_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let usk = hibe.extract(&mut rng, &sk, id.clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id);
    let k_dec = hibe.decrypt(&usk, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_delegation_l1_to_l2_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let usk1 = hibe.extract(&mut rng, &sk, id_l1.clone());
    let usk2 = hibe.delegate(&mut rng, &dk, &usk1, id_l1, id[1].clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_l2);
    let k_dec = hibe.decrypt(&usk2, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_delegation_chained_l1_to_l4_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);
    let id_l3 = Vec::from(&id[0..3]);
    let id_l4 = Vec::from(&id[0..4]);

    let usk1 = hibe.extract(&mut rng, &sk, id_l1.clone());
    let usk2 = hibe.delegate(&mut rng, &dk, &usk1, id_l1, id[1].clone());
    let usk3 = hibe.delegate(&mut rng, &dk, &usk2, id_l2, id[2].clone());
    let usk4 = hibe.delegate(&mut rng, &dk, &usk3, id_l3, id[3].clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_l4);
    let k_dec = hibe.decrypt(&usk4, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_extract_and_delegated_key_both_decrypt_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, dk, sk) = hibe.setup(&mut rng);
    let id = rand_hierarchy(4, gamma);

    let id_l1 = Vec::from(&id[0..1]);
    let id_l2 = Vec::from(&id[0..2]);

    let usk_direct = hibe.extract(&mut rng, &sk, id_l2.clone());

    let usk1 = hibe.extract(&mut rng, &sk, id_l1.clone());
    let usk_delegated = hibe.delegate(&mut rng, &dk, &usk1, id_l1, id[1].clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_l2);
    assert_eq!(k_enc, hibe.decrypt(&usk_direct, &ct));
    assert_eq!(k_enc, hibe.decrypt(&usk_delegated, &ct));
}

#[test]
fn unbounded_hibe_rerand_preserves_decryption_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(4, gamma);
    let id_l2 = Vec::from(&id[0..2]);

    let usk = hibe.extract(&mut rng, &sk, id_l2.clone());
    let usk_rerand = hibe.rerand_usk(&mut rng, &dk, id_l2.clone(), &usk);

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_l2.clone());
    let k_dec = hibe.decrypt(&usk_rerand, &ct);
    assert_eq!(k_enc, k_dec);
}

#[test]
fn unbounded_hibe_wrong_identity_cannot_decrypt_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id_a = rand_hierarchy(4, gamma);
    let id_b = rand_hierarchy(4, gamma - 1);
    let usk_a = hibe.extract(&mut rng, &sk, id_a);

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_b);
    let k_dec = hibe.decrypt(&usk_a, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
#[should_panic]
fn unbounded_hibe_child_cannot_decrypt_parent_ciphertext_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);

    let id = rand_hierarchy(2, gamma);
    let id_parent = Vec::from(&id[0..1]);
    let id_child = Vec::from(&id[0..2]);

    let usk_child = hibe.extract(&mut rng, &sk, id_child);

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, id_parent);
    let k_dec = hibe.decrypt(&usk_child, &ct);
    assert_ne!(k_enc, k_dec);
}
