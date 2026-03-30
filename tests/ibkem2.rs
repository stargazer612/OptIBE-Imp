use ibe_schemes::*;
use rand::thread_rng;

#[test]
fn test_ibkem2_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let lambda = 128;

    let ibkem = IBKEM2::new(k, msg_len, lambda);
    let (pk, sk) = ibkem.setup(&mut rng);

    let (_, identity) = generate_email_and_hash_identity(128);

    let usk = ibkem.extract(&mut rng, &sk, &identity);
    let (ct, k) = ibkem.encrypt(&mut rng, &pk, &identity);
    let k_dec = ibkem.decrypt(&pk, &usk, &identity, &ct);

    assert!(k_dec.is_some_and(|k_dec| k_dec == k));
}

#[test]
fn test_ibkem2_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let lambda = 128;

    let ibkem = IBKEM2::new(k, msg_len, lambda);
    let (pk, sk) = ibkem.setup(&mut rng);

    let (_, identity) = generate_email_and_hash_identity(128);
    let (ct, _) = ibkem.encrypt(&mut rng, &pk, &identity);

    let (_, new_identity) = generate_email_and_hash_identity(128);
    let new_usk = ibkem.extract(&mut rng, &sk, &new_identity);
    let k_dec = ibkem.decrypt(&pk, &new_usk, &new_identity, &ct);

    assert!(k_dec.is_none());
}
