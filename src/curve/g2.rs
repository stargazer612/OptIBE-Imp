use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::Fr;
use ark_ec::CurveGroup;
use ark_ec::PrimeGroup;
use ark_ec::ScalarMul;
use ark_ec::VariableBaseMSM;
use ark_ff::UniformRand;
use ark_ff::Zero;

use rand::Rng;

pub use ark_bls12_381::G2Affine;

#[derive(Default, Copy, Clone, PartialEq)]
pub struct G2(pub ark_bls12_381::G2Projective);

impl G2 {
    pub fn zero() -> G2 {
        G2(ark_bls12_381::G2Projective::zero())
    }

    pub fn generator() -> G2 {
        G2(ark_bls12_381::G2Projective::generator())
    }

    pub fn lift(x: Fr) -> G2 {
        G2::generator() * x
    }

    pub fn batch_lift(scalars: &[Fr]) -> Vec<G2> {
        let res = ark_bls12_381::G2Projective::generator().batch_mul(scalars);
        res.iter().map(|&g| G2(g.into())).collect()
    }

    pub fn rand<T: Rng>(rng: &mut T) -> G2 {
        G2(ark_bls12_381::G2Projective::rand(rng))
    }

    pub fn msm(bases: &[G2], scalars: &[Fr]) -> G2 {
        let bases = bases.iter().map(|g| g.0.into_affine()).collect::<Vec<_>>();
        let res: ark_bls12_381::G2Projective = VariableBaseMSM::msm(&bases, scalars).unwrap();
        G2(res)
    }

    pub fn batch_mul(base: G2, scalars: &[Fr]) -> Vec<G2> {
        let res = base.0.batch_mul(scalars);
        res.iter().map(|&g| G2(g.into())).collect()
    }
}

impl Add<G2> for G2 {
    type Output = G2;

    fn add(self, other: G2) -> G2 {
        G2(self.0 + other.0)
    }
}

impl Add<G2> for &G2 {
    type Output = G2;

    fn add(self, other: G2) -> G2 {
        G2(self.0 + other.0)
    }
}

impl Add<&G2> for &G2 {
    type Output = G2;

    fn add(self, other: &G2) -> G2 {
        G2(self.0 + other.0)
    }
}

impl AddAssign<G2> for G2 {
    fn add_assign(&mut self, other: G2) {
        self.0 = self.0 + other.0;
    }
}

impl AddAssign<&G2> for G2 {
    fn add_assign(&mut self, other: &G2) {
        self.0 = self.0 + other.0;
    }
}

impl Sub<G2> for G2 {
    type Output = G2;

    fn sub(self, other: G2) -> G2 {
        G2(self.0 - other.0)
    }
}

impl Sub<G2> for &G2 {
    type Output = G2;

    fn sub(self, other: G2) -> G2 {
        G2(self.0 - other.0)
    }
}

impl Sub<&G2> for &G2 {
    type Output = G2;

    fn sub(self, other: &G2) -> G2 {
        G2(self.0 - other.0)
    }
}

impl SubAssign<G2> for G2 {
    fn sub_assign(&mut self, other: G2) {
        self.0 = self.0 - other.0;
    }
}

impl SubAssign<&G2> for G2 {
    fn sub_assign(&mut self, other: &G2) {
        self.0 = self.0 - other.0;
    }
}

impl Neg for G2 {
    type Output = G2;

    fn neg(self) -> G2 {
        G2(-self.0)
    }
}

impl Neg for &G2 {
    type Output = G2;

    fn neg(self) -> G2 {
        G2(-self.0)
    }
}

impl Mul<Fr> for G2 {
    type Output = G2;

    fn mul(self, other: Fr) -> G2 {
        G2(self.0 * other)
    }
}

impl Mul<Fr> for &G2 {
    type Output = G2;

    fn mul(self, other: Fr) -> G2 {
        G2(self.0 * other)
    }
}

impl Mul<&Fr> for &G2 {
    type Output = G2;

    fn mul(self, other: &Fr) -> G2 {
        G2(self.0 * other)
    }
}

impl MulAssign<Fr> for G2 {
    fn mul_assign(&mut self, other: Fr) {
        self.0 = self.0 * other;
    }
}

impl MulAssign<&Fr> for G2 {
    fn mul_assign(&mut self, other: &Fr) {
        self.0 = self.0 * other;
    }
}

impl<'a> Sum<&'a G2> for G2 {
    fn sum<I: Iterator<Item = &'a G2>>(i: I) -> G2 {
        i.fold(G2::zero(), |x, &y| x + y)
    }
}
