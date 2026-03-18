use ark_bls12_381;
use ark_bls12_381::Bls12_381;
use ark_ec::{PrimeGroup, pairing::Pairing};

use rand::thread_rng;

use ibe_schemes::curve::*;

#[test]
fn gt_gen_correct() {
    let g1 = ark_bls12_381::G1Projective::generator();
    let g2 = ark_bls12_381::G2Projective::generator();
    let exp = Bls12_381::pairing(g1, g2).0;

    let rec = Gt::generator();

    assert_eq!(exp, rec.0);
}

#[test]
fn test_random_k_ary_g2() {
    let mut rng = thread_rng();
    for _ in 0..100 {
        let g = ark_bls12_381::G2Projective::rand(&mut rng);
        let x = ark_bls12_381::Fr::rand(&mut rng);
        let exp = g * x;

        let g = G2(g);
        let rec = g * x;
        assert_eq!(exp, rec.0);
    }
}

#[test]
fn test_random_k_ary_gt() {
    let mut rng = thread_rng();
    for _ in 0..100 {
        let gt = ark_bls12_381::Fq12::rand(&mut rng);
        let x = ark_bls12_381::Fr::rand(&mut rng);
        let exp = gt.pow(x.into_bigint());

        let gt = Gt(gt);
        let rec = gt.pow(x);
        assert_eq!(exp, rec.0);
    }
}
