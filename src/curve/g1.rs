use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::Fr;
use ark_ec::PrimeGroup;
use ark_ff::UniformRand;
use ark_ff::Zero;

use rand::Rng;

pub use ark_bls12_381::G1Affine;

#[derive(Default, Copy, Clone)]
pub struct G1(pub ark_bls12_381::G1Projective);

impl G1 {
    pub fn zero() -> G1 {
        G1(ark_bls12_381::G1Projective::zero())
    }

    pub fn generator() -> G1 {
        G1(ark_bls12_381::G1Projective::generator())
    }

    pub fn lift(x: Fr) -> G1 {
        G1::generator() * x
    }

    pub fn rand<T: Rng>(rng: &mut T) -> G1 {
        G1(ark_bls12_381::G1Projective::rand(rng))
    }

    pub fn hash(_id: &str) -> G1Affine {
        todo!("Implement me")
    }
}

impl Add<G1> for G1 {
    type Output = G1;

    fn add(self, other: G1) -> G1 {
        G1(self.0 + other.0)
    }
}

impl Add<G1> for &G1 {
    type Output = G1;

    fn add(self, other: G1) -> G1 {
        G1(self.0 + other.0)
    }
}

impl Add<&G1> for &G1 {
    type Output = G1;

    fn add(self, other: &G1) -> G1 {
        G1(self.0 + other.0)
    }
}

impl AddAssign<G1> for G1 {
    fn add_assign(&mut self, other: G1) {
        self.0 = self.0 + other.0;
    }
}

impl AddAssign<&G1> for G1 {
    fn add_assign(&mut self, other: &G1) {
        self.0 = self.0 + other.0;
    }
}

impl Sub<G1> for G1 {
    type Output = G1;

    fn sub(self, other: G1) -> G1 {
        G1(self.0 - other.0)
    }
}

impl Sub<G1> for &G1 {
    type Output = G1;

    fn sub(self, other: G1) -> G1 {
        G1(self.0 - other.0)
    }
}

impl Sub<&G1> for &G1 {
    type Output = G1;

    fn sub(self, other: &G1) -> G1 {
        G1(self.0 - other.0)
    }
}

impl SubAssign<G1> for G1 {
    fn sub_assign(&mut self, other: G1) {
        self.0 = self.0 - other.0;
    }
}

impl SubAssign<&G1> for G1 {
    fn sub_assign(&mut self, other: &G1) {
        self.0 = self.0 - other.0;
    }
}

impl Neg for G1 {
    type Output = G1;

    fn neg(self) -> G1 {
        G1(-self.0)
    }
}

impl Neg for &G1 {
    type Output = G1;

    fn neg(self) -> G1 {
        G1(-self.0)
    }
}

impl Mul<Fr> for G1 {
    type Output = G1;

    fn mul(self, other: Fr) -> G1 {
        G1(self.0 * other)
    }
}

impl Mul<Fr> for &G1 {
    type Output = G1;

    fn mul(self, other: Fr) -> G1 {
        G1(self.0 * other)
    }
}

impl Mul<&Fr> for &G1 {
    type Output = G1;

    fn mul(self, other: &Fr) -> G1 {
        G1(self.0 * other)
    }
}

impl MulAssign<Fr> for G1 {
    fn mul_assign(&mut self, other: Fr) {
        self.0 = self.0 * other;
    }
}

impl MulAssign<&Fr> for G1 {
    fn mul_assign(&mut self, other: &Fr) {
        self.0 = self.0 * other;
    }
}
