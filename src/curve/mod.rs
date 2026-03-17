use ark_bls12_381::Bls12_381;
use ark_ec::pairing::Pairing;

pub use ark_bls12_381::Fr;
pub use ark_ff::{Field, One, PrimeField, UniformRand, Zero};

pub use ark_std::rand::Rng;

const G1_MSM_THRESHOLD: usize = 4;
const G1_BATCH_MUL_THRESHOLD: usize = 20;

const G2_MSM_THRESHOLD: usize = 3;
const G2_BATCH_MUL_THRESHOLD: usize = 10;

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

mod hashing;
pub use hashing::*;
