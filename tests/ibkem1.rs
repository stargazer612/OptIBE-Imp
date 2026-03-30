use rand::thread_rng;

use ibe_schemes::IBKEM1;

#[test]
fn test_ibkem1_ok() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let ibkem = IBKEM1::new(k, msg_len);
    let (pk, sk) = ibkem.setup(&mut rng);

    let identity = String::from("ABCDEFG");

    let usk = ibkem.extract(&mut rng, &sk, identity.clone());
    let (ct, k_enc) = ibkem.encrypt(&mut rng, &pk, identity);
    let k_dec = ibkem.decrypt(&usk, &ct);

    assert!(k_dec.is_some_and(|k| k == k_enc));
}

#[test]
fn test_ibkem1_fail() {
    let mut rng = thread_rng();
    let k = 2;
    let msg_len = 128;
    let ibkem = IBKEM1::new(k, msg_len);
    let (pk, sk) = ibkem.setup(&mut rng);

    let identity = String::from("ABCDEF");
    let (ct, _) = ibkem.encrypt(&mut rng, &pk, identity);

    let new_identity = String::from("ABCDEFG");
    let new_usk = ibkem.extract(&mut rng, &sk, new_identity);
    let k_dec = ibkem.decrypt(&new_usk, &ct);

    assert!(k_dec.is_none());
}
