use super::{Fr, G1};

use crate::blake3::Blake3;
use ark_bls12_381::g1::Config as G1Config;
use ark_ec::hashing::HashToCurve;
// use ark_ec::hashing::curve_maps::wb::WBMap;
// use ark_ec::hashing::map_to_curve_hasher::MapToCurveBasedHasher;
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

mod swift_ec;
use swift_ec::*;

// fn default_hash_to_g1(id: &str) -> G1 {
//     let domain = IDENT_DOMAIN.as_bytes();
//     let g_mapper = MapToCurveBasedHasher::<
//         Projective<G1Config>,
//         DefaultFieldHasher<Blake3, DEFAULT_FIELD_HASHER_SEC_PARAM>,
//         WBMap<G1Config>,
//     >::new(domain)
//     .unwrap();
//     let mut input = Vec::new();
//     input.extend_from_slice(&blake3_hash_bytes(id.as_bytes()));
//     let g = g_mapper.hash(input.as_slice()).unwrap();
//     G1(g.into())
// }

fn swift_hash_to_g1(id: &str) -> G1 {
    let domain = IDENT_DOMAIN.as_bytes();
    let g_mapper = SwiftMapToCurveBasedHasher::<
        Projective<G1Config>,
        DefaultFieldHasher<Blake3, DEFAULT_FIELD_HASHER_SEC_PARAM>,
        SwiftECMap<G1Config>,
    >::new(domain)
    .unwrap();
    let mut input = Vec::new();
    input.extend_from_slice(&blake3_hash_bytes(id.as_bytes()));
    let g = g_mapper.hash(id.as_bytes()).unwrap();
    G1(g.into())
}

pub fn hash_to_g1(id: &str) -> G1 {
    // default_hash_to_g1(id);
    swift_hash_to_g1(id)
}
