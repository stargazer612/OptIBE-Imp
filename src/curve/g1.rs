use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::Fr;
use ark_ec::AdditiveGroup;
use ark_ec::CurveGroup;
use ark_ec::PrimeGroup;
use ark_ec::ScalarMul;
use ark_ec::VariableBaseMSM;
use ark_ff::BigInteger;
use ark_ff::PrimeField;
use ark_ff::UniformRand;
use ark_ff::Zero;

use rand::Rng;

pub use ark_bls12_381::G1Affine;

#[derive(Default, Copy, Clone, PartialEq, Debug)]
pub struct G1(pub ark_bls12_381::G1Projective);

impl Zero for G1 {
    fn zero() -> G1 {
        G1(ark_bls12_381::G1Projective::zero())
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

impl G1 {
    pub fn generator() -> G1 {
        G1(ark_bls12_381::G1Projective::generator())
    }

    pub fn lift(x: Fr) -> G1 {
        G1::generator() * x
    }

    pub fn batch_lift(scalars: &[Fr]) -> Vec<G1> {
        G1::batch_mul(G1::generator(), scalars)
    }

    pub fn rand<T: Rng>(rng: &mut T) -> G1 {
        G1(ark_bls12_381::G1Projective::rand(rng))
    }

    pub fn msm(bases: &[G1], scalars: &[Fr]) -> G1 {
        debug_assert!(
            bases.len() == scalars.len(),
            "MSM must have equal number of bases and scalars"
        );
        if scalars.len() >= super::G1_MSM_THRESHOLD {
            let bases = bases.iter().map(|g| g.0.into_affine()).collect::<Vec<_>>();
            let res: ark_bls12_381::G1Projective = VariableBaseMSM::msm(&bases, scalars).unwrap();
            G1(res)
        } else {
            let mut res = G1::zero();
            for (b, s) in bases.iter().zip(scalars) {
                res += b * s;
            }
            res
        }
    }

    pub fn batch_mul(base: G1, scalars: &[Fr]) -> Vec<G1> {
        if scalars.len() >= super::G1_BATCH_MUL_THRESHOLD {
            let res = base.0.batch_mul(scalars);
            res.iter().map(|&g| G1(g.into())).collect()
        } else {
            scalars.iter().map(|&s| base * s).collect()
        }
    }

    pub fn into_affine(&self) -> G1Affine {
        self.0.into_affine()
    }

    pub fn double(&self) -> G1 {
        G1(self.0.double())
    }

    pub fn serialize_x(&self) -> Vec<u8> {
        let affine = self.0.into_affine();
        affine.x.into_bigint().to_bytes_le()
    }

    pub fn serialize_y(&self) -> Vec<u8> {
        let affine = self.0.into_affine();
        affine.y.into_bigint().to_bytes_le()
    }
}

impl From<G1Affine> for G1 {
    fn from(other: G1Affine) -> G1 {
        G1(other.into())
    }
}

impl From<&G1Affine> for G1 {
    fn from(other: &G1Affine) -> G1 {
        G1((*other).into())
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

impl Add<G1Affine> for G1 {
    type Output = G1;

    fn add(self, other: G1Affine) -> G1 {
        G1(self.0 + other)
    }
}

impl Add<&G1Affine> for G1 {
    type Output = G1;

    fn add(self, other: &G1Affine) -> G1 {
        G1(self.0 + other)
    }
}

impl Add<G1Affine> for &G1 {
    type Output = G1;

    fn add(self, other: G1Affine) -> G1 {
        G1(self.0 + other)
    }
}

impl Add<&G1Affine> for &G1 {
    type Output = G1;

    fn add(self, other: &G1Affine) -> G1 {
        G1(self.0 + other)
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

impl AddAssign<G1Affine> for G1 {
    fn add_assign(&mut self, other: G1Affine) {
        self.0 = self.0 + other;
    }
}

impl AddAssign<&G1Affine> for G1 {
    fn add_assign(&mut self, other: &G1Affine) {
        self.0 = self.0 + other;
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

impl Sub<G1Affine> for G1 {
    type Output = G1;

    fn sub(self, other: G1Affine) -> G1 {
        G1(self.0 - other)
    }
}

impl Sub<&G1Affine> for G1 {
    type Output = G1;

    fn sub(self, other: &G1Affine) -> G1 {
        G1(self.0 - other)
    }
}

impl Sub<&G1Affine> for &G1 {
    type Output = G1;

    fn sub(self, other: &G1Affine) -> G1 {
        G1(self.0 - other)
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

impl SubAssign<G1Affine> for G1 {
    fn sub_assign(&mut self, other: G1Affine) {
        self.0 = self.0 - other;
    }
}

impl SubAssign<&G1Affine> for G1 {
    fn sub_assign(&mut self, other: &G1Affine) {
        self.0 = self.0 - other;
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
