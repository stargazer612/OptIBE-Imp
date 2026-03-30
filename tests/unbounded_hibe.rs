use ibe_schemes::*;
use rand::thread_rng;

#[test]
fn unbounded_hibe_enc_dec_level_1_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l1 = id[0..1].to_vec();
    let usk = hibe.extract(&mut rng, &sk, &id_l1);
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l1);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l2 = id[0..2].to_vec();
    let usk = hibe.extract(&mut rng, &sk, &id_l2);
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l2);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l3 = id[0..3].to_vec();
    let usk = hibe.extract(&mut rng, &sk, &id_l3);
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l3);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l4 = id[0..4].to_vec();
    let usk = hibe.extract(&mut rng, &sk, &id_l4);
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l4);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l1 = id[0..1].to_vec();
    let usk1 = hibe.extract(&mut rng, &sk, &id_l1);
    let usk2 = hibe.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let id_l2 = id[0..2].to_vec();
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l2);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l1 = id[0..1].to_vec();
    let usk1 = hibe.extract(&mut rng, &sk, &id_l1);

    let id_l2 = id[0..2].to_vec();
    let usk2 = hibe.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let id_l3 = id[0..3].to_vec();
    let usk3 = hibe.delegate(&mut rng, &dk, &usk2, &id_l2, id[2].clone());

    let usk4 = hibe.delegate(&mut rng, &dk, &usk3, &id_l3, id[3].clone());

    let id_l4 = id[0..4].to_vec();
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l4);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let usk_direct = hibe.extract(&mut rng, &sk, &id_l2);

    let usk1 = hibe.extract(&mut rng, &sk, &id_l1);
    let usk_delegated = hibe.delegate(&mut rng, &dk, &usk1, &id_l1, id[1].clone());

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l2);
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
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l2 = id[0..2].to_vec();
    let usk = hibe.extract(&mut rng, &sk, &id_l2);
    let usk_rerand = hibe.rerand_usk(&mut rng, &dk, &id_l2, &usk);

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l2);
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
    let (_, id_a) = generate_hierarchical_identity(4, gamma);
    let (_, id_b) = generate_hierarchical_identity(4, gamma);

    let id_l2_a = id_a[0..2].to_vec();
    let usk_a = hibe.extract(&mut rng, &sk, &id_l2_a);

    let id_wrong = vec![id_a[0].clone(), id_b[1].clone()];
    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_wrong);
    let k_dec = hibe.decrypt(&usk_a, &ct);
    assert_ne!(k_enc, k_dec);
}

#[test]
#[should_panic]
fn unbounded_hibe_parent_cannot_decrypt_child_ciphertext_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let gamma = 8;
    let hibe = UnboundedHIBE::new(k, gamma);
    let (pk, _dk, sk) = hibe.setup(&mut rng);
    let (_, id) = generate_hierarchical_identity(4, gamma);

    let id_l1 = id[0..1].to_vec();
    let id_l2 = id[0..2].to_vec();

    let usk1 = hibe.extract(&mut rng, &sk, &id_l1);

    let (k_enc, ct) = hibe.encrypt(&mut rng, &pk, &id_l2);
    let k_dec = hibe.decrypt(&usk1, &ct);
    assert_ne!(k_enc, k_dec);
}
