use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::Fr;
use ark_ff::{Field, PrimeField, UniformRand};
use ark_ff::{One, Zero};

use rand::Rng;

#[derive(Default, Copy, Clone, PartialEq)]
pub struct Gt(pub ark_bls12_381::Fq12);

impl Gt {
    pub fn zero() -> Gt {
        Gt(ark_bls12_381::Fq12::zero())
    }

    pub fn one() -> Gt {
        Gt(ark_bls12_381::Fq12::one())
    }

    pub fn generator() -> Gt {
        super::pairing(&super::G1::generator(), &super::G2::generator())
    }

    pub fn lift(x: Fr) -> Gt {
        Self::generator().pow(x)
    }

    pub fn rand<T: Rng>(rng: &mut T) -> Gt {
        Gt(ark_bls12_381::Fq12::rand(rng))
    }

    pub fn pow(&self, exp: Fr) -> Gt {
        Gt(self.0.pow(exp.into_bigint()))
    }
}

impl Add<Gt> for Gt {
    type Output = Gt;

    fn add(self, other: Gt) -> Gt {
        Gt(self.0 + other.0)
    }
}

impl Add<Gt> for &Gt {
    type Output = Gt;

    fn add(self, other: Gt) -> Gt {
        Gt(self.0 + other.0)
    }
}

impl Add<&Gt> for &Gt {
    type Output = Gt;

    fn add(self, other: &Gt) -> Gt {
        Gt(self.0 + other.0)
    }
}

impl AddAssign<Gt> for Gt {
    fn add_assign(&mut self, other: Gt) {
        self.0 = self.0 + other.0;
    }
}

impl AddAssign<&Gt> for Gt {
    fn add_assign(&mut self, other: &Gt) {
        self.0 = self.0 + other.0;
    }
}

impl Sub<Gt> for Gt {
    type Output = Gt;

    fn sub(self, other: Gt) -> Gt {
        Gt(self.0 - other.0)
    }
}

impl Sub<Gt> for &Gt {
    type Output = Gt;

    fn sub(self, other: Gt) -> Gt {
        Gt(self.0 - other.0)
    }
}

impl Sub<&Gt> for &Gt {
    type Output = Gt;

    fn sub(self, other: &Gt) -> Gt {
        Gt(self.0 - other.0)
    }
}

impl SubAssign<Gt> for Gt {
    fn sub_assign(&mut self, other: Gt) {
        self.0 = self.0 - other.0;
    }
}

impl SubAssign<&Gt> for Gt {
    fn sub_assign(&mut self, other: &Gt) {
        self.0 = self.0 - other.0;
    }
}

impl Neg for Gt {
    type Output = Gt;

    fn neg(self) -> Gt {
        Gt(-self.0)
    }
}

impl Neg for &Gt {
    type Output = Gt;

    fn neg(self) -> Gt {
        Gt(-self.0)
    }
}

impl Mul<Gt> for Gt {
    type Output = Gt;

    fn mul(self, other: Gt) -> Gt {
        Gt(self.0 * other.0)
    }
}

impl Mul<Gt> for &Gt {
    type Output = Gt;

    fn mul(self, other: Gt) -> Gt {
        Gt(self.0 * other.0)
    }
}

impl Mul<&Gt> for &Gt {
    type Output = Gt;

    fn mul(self, other: &Gt) -> Gt {
        Gt(self.0 * other.0)
    }
}

impl MulAssign<Gt> for Gt {
    fn mul_assign(&mut self, other: Gt) {
        self.0 = self.0 * other.0;
    }
}

impl MulAssign<&Gt> for Gt {
    fn mul_assign(&mut self, other: &Gt) {
        self.0 = self.0 * other.0;
    }
}

impl Div<Gt> for Gt {
    type Output = Gt;

    fn div(self, other: Gt) -> Gt {
        Gt(self.0 / other.0)
    }
}

impl Div<Gt> for &Gt {
    type Output = Gt;

    fn div(self, other: Gt) -> Gt {
        Gt(self.0 / other.0)
    }
}

impl Div<&Gt> for &Gt {
    type Output = Gt;

    fn div(self, other: &Gt) -> Gt {
        Gt(self.0 / other.0)
    }
}

impl DivAssign<Gt> for Gt {
    fn div_assign(&mut self, other: Gt) {
        self.0 = self.0 / other.0;
    }
}

impl DivAssign<&Gt> for Gt {
    fn div_assign(&mut self, other: &Gt) {
        self.0 = self.0 / other.0;
    }
}
