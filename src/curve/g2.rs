use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::Fr;
use ark_ec::AdditiveGroup;
use ark_ec::CurveGroup;
use ark_ec::PrimeGroup;
use ark_ec::ScalarMul;
use ark_ec::VariableBaseMSM;
use ark_ff::Zero;
use ark_ff::{BigInt, BigInteger};
use ark_ff::{PrimeField, UniformRand};

use rand::Rng;

pub use ark_bls12_381::G2Affine;

#[derive(Default, Copy, Clone, PartialEq, Debug)]
pub struct G2(pub ark_bls12_381::G2Projective);

impl Zero for G2 {
    fn zero() -> G2 {
        G2(ark_bls12_381::G2Projective::zero())
    }

    fn is_zero(&self) -> bool {
        self.0.is_zero()
    }
}

impl G2 {
    pub fn generator() -> G2 {
        G2(ark_bls12_381::G2Projective::generator())
    }

    pub fn lift(x: Fr) -> G2 {
        G2::generator() * x
    }

    pub fn batch_lift(scalars: &[Fr]) -> Vec<G2> {
        G2::batch_mul(G2::generator(), scalars)
    }

    pub fn rand<T: Rng>(rng: &mut T) -> G2 {
        G2(ark_bls12_381::G2Projective::rand(rng))
    }

    pub fn msm(bases: &[G2], scalars: &[Fr]) -> G2 {
        debug_assert!(
            bases.len() == scalars.len(),
            "MSM must have equal number of bases and scalars"
        );
        if scalars.len() >= super::G2_MSM_THRESHOLD {
            let bases = bases.iter().map(|g| g.0.into_affine()).collect::<Vec<_>>();
            let res: ark_bls12_381::G2Projective = VariableBaseMSM::msm(&bases, scalars).unwrap();
            G2(res)
        } else {
            let mut res = G2::zero();
            for (b, s) in bases.iter().zip(scalars) {
                res += b * s;
            }
            res
        }
    }

    pub fn batch_mul(base: G2, scalars: &[Fr]) -> Vec<G2> {
        if scalars.len() >= super::G2_BATCH_MUL_THRESHOLD {
            let res = base.0.batch_mul(scalars);
            res.iter().map(|&g| G2(g.into())).collect()
        } else {
            scalars.iter().map(|&s| base * s).collect()
        }
    }

    pub fn into_affine(&self) -> G2Affine {
        self.0.into_affine()
    }

    pub fn double(&self) -> G2 {
        G2(self.0.double())
    }
}

impl From<G2Affine> for G2 {
    fn from(other: G2Affine) -> G2 {
        G2(other.into())
    }
}

impl From<&G2Affine> for G2 {
    fn from(other: &G2Affine) -> G2 {
        G2((*other).into())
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

impl Add<G2Affine> for G2 {
    type Output = G2;

    fn add(self, other: G2Affine) -> G2 {
        G2(self.0 + other)
    }
}

impl Add<&G2Affine> for G2 {
    type Output = G2;

    fn add(self, other: &G2Affine) -> G2 {
        G2(self.0 + other)
    }
}

impl Add<G2Affine> for &G2 {
    type Output = G2;

    fn add(self, other: G2Affine) -> G2 {
        G2(self.0 + other)
    }
}

impl Add<&G2Affine> for &G2 {
    type Output = G2;

    fn add(self, other: &G2Affine) -> G2 {
        G2(self.0 + other)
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

impl AddAssign<G2Affine> for G2 {
    fn add_assign(&mut self, other: G2Affine) {
        self.0 = self.0 + other;
    }
}

impl AddAssign<&G2Affine> for G2 {
    fn add_assign(&mut self, other: &G2Affine) {
        self.0 = self.0 + other;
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

impl Sub<G2Affine> for G2 {
    type Output = G2;

    fn sub(self, other: G2Affine) -> G2 {
        G2(self.0 - other)
    }
}

impl Sub<&G2Affine> for G2 {
    type Output = G2;

    fn sub(self, other: &G2Affine) -> G2 {
        G2(self.0 - other)
    }
}

impl Sub<&G2Affine> for &G2 {
    type Output = G2;

    fn sub(self, other: &G2Affine) -> G2 {
        G2(self.0 - other)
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

impl SubAssign<G2Affine> for G2 {
    fn sub_assign(&mut self, other: G2Affine) {
        self.0 = self.0 - other;
    }
}

impl SubAssign<&G2Affine> for G2 {
    fn sub_assign(&mut self, other: &G2Affine) {
        self.0 = self.0 - other;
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
        k_ary(self, other.into_bigint())
    }
}

impl Mul<Fr> for &G2 {
    type Output = G2;

    fn mul(self, other: Fr) -> G2 {
        k_ary(*self, other.into_bigint())
    }
}

impl Mul<&Fr> for &G2 {
    type Output = G2;

    fn mul(self, other: &Fr) -> G2 {
        k_ary(*self, other.into_bigint())
    }
}

impl MulAssign<Fr> for G2 {
    fn mul_assign(&mut self, other: Fr) {
        self.0 = k_ary(*self, other.into_bigint()).0;
    }
}

impl MulAssign<&Fr> for G2 {
    fn mul_assign(&mut self, other: &Fr) {
        self.0 = k_ary(*self, other.into_bigint()).0;
    }
}

impl<'a> Sum<&'a G2> for G2 {
    fn sum<I: Iterator<Item = &'a G2>>(i: I) -> G2 {
        i.fold(G2::zero(), |x, &y| x + y)
    }
}

fn k_ary(x: G2, s: BigInt<4>) -> G2 {
    let bytes = s.to_bytes_be();
    let mut nibbles = Vec::with_capacity(64);
    for b in bytes {
        nibbles.push((b >> 4) & 0xF);
        nibbles.push(b & 0xF);
    }

    // Precompute
    let mut lut = Vec::with_capacity(16);
    lut.push(G2::zero());
    lut.push(x);
    for i in 2..16 {
        lut.push(lut[i - 1] + x);
    }

    // Exponentiation
    let mut res: G2 = lut[nibbles[0] as usize];
    for n in nibbles[1..64].iter() {
        res = res.double().double().double().double();
        res += lut[*n as usize];
    }
    res
}
