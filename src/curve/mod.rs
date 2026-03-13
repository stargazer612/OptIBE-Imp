use ark_bls12_381::Bls12_381;
use ark_ec::pairing::Pairing;

pub use ark_bls12_381::Fr;
pub use ark_ff::{Field, One, PrimeField, UniformRand, Zero};

pub use ark_std::rand::Rng;

mod g1;
pub use g1::*;

mod g2;
pub use g2::*;

mod gt;
pub use gt::*;

pub fn pairing(g1: G1, g2: G2) -> Gt {
    Gt(Bls12_381::pairing(g1.0, g2.0).0)
}

pub fn multi_pairing(g1s: &[G1], g2s: &[G2]) -> Gt {
    Gt(Bls12_381::multi_pairing(g1s.iter().map(|g| g.0), g2s.iter().map(|h| h.0)).0)
}

use crate::blake3::Blake3;
use ark_bls12_381::g1::Config as G1Config;
use ark_ec::hashing::HashToCurve;
use ark_ec::hashing::curve_maps::wb::WBMap;
use ark_ec::hashing::map_to_curve_hasher::MapToCurveBasedHasher;
use ark_ec::short_weierstrass::Projective;
use ark_ff::fields::field_hashers::{DefaultFieldHasher, HashToField};

const IDENT_DOMAIN: &str = "IDENTITY";
const DEFAULT_FIELD_HASHER_SEC_PARAM: usize = 128;

fn blake3_hash_bytes(input: &[u8]) -> Vec<u8> {
    Blake3::default().hash(input).to_vec()
}

pub fn hash_to_fr(id: &str) -> Fr {
    let domain = IDENT_DOMAIN.as_bytes();
    let hasher = <DefaultFieldHasher<Blake3> as HashToField<Fr>>::new(domain);
    hasher.hash_to_field::<1>(id.as_bytes())[0]
}

pub fn hash_to_g1(id: &str) -> G1 {
    let domain = IDENT_DOMAIN.as_bytes();
    let g_mapper = MapToCurveBasedHasher::<
        Projective<G1Config>,
        DefaultFieldHasher<Blake3, DEFAULT_FIELD_HASHER_SEC_PARAM>,
        WBMap<G1Config>,
    >::new(domain)
    .unwrap();
    let mut input = Vec::new();
    input.extend_from_slice(&blake3_hash_bytes(id.as_bytes()));
    let g = g_mapper.hash(input.as_slice()).unwrap();
    G1(g.into())
}
