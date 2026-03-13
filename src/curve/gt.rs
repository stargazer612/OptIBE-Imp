use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use ark_bls12_381;
use ark_bls12_381::{Fq2, Fq6, Fq12, Fr};
use ark_ff::MontFp;
use ark_ff::{BigInt, BigInteger};
use ark_ff::{Field, PrimeField, UniformRand};
use ark_ff::{One, Zero};

use rand::Rng;

#[derive(Default, Copy, Clone, PartialEq)]
pub struct Gt(pub Fq12);

impl Gt {
    pub fn zero() -> Gt {
        Gt(Fq12::zero())
    }

    pub fn one() -> Gt {
        Gt(Fq12::one())
    }

    pub fn generator() -> Gt {
        Gt(Fq12::new(
            Fq6::new(
                Fq2::new(
                    MontFp!(
                        "2819105605953691245277803056322684086884703000473961065716485506033588504203831029066448642358042597501014294104502"
                    ),
                    MontFp!(
                        "1323968232986996742571315206151405965104242542339680722164220900812303524334628370163366153839984196298685227734799"
                    ),
                ),
                Fq2::new(
                    MontFp!(
                        "2987335049721312504428602988447616328830341722376962214011674875969052835043875658579425548512925634040144704192135"
                    ),
                    MontFp!(
                        "3879723582452552452538684314479081967502111497413076598816163759028842927668327542875108457755966417881797966271311"
                    ),
                ),
                Fq2::new(
                    MontFp!(
                        "261508182517997003171385743374653339186059518494239543139839025878870012614975302676296704930880982238308326681253"
                    ),
                    MontFp!(
                        "231488992246460459663813598342448669854473942105054381511346786719005883340876032043606739070883099647773793170614"
                    ),
                ),
            ),
            Fq6::new(
                Fq2::new(
                    MontFp!(
                        "3993582095516422658773669068931361134188738159766715576187490305611759126554796569868053818105850661142222948198557"
                    ),
                    MontFp!(
                        "1074773511698422344502264006159859710502164045911412750831641680783012525555872467108249271286757399121183508900634"
                    ),
                ),
                Fq2::new(
                    MontFp!(
                        "2727588299083545686739024317998512740561167011046940249988557419323068809019137624943703910267790601287073339193943"
                    ),
                    MontFp!(
                        "493643299814437640914745677854369670041080344349607504656543355799077485536288866009245028091988146107059514546594"
                    ),
                ),
                Fq2::new(
                    MontFp!(
                        "734401332196641441839439105942623141234148957972407782257355060229193854324927417865401895596108124443575283868655"
                    ),
                    MontFp!(
                        "2348330098288556420918672502923664952620152483128593484301759394583320358354186482723629999370241674973832318248497"
                    ),
                ),
            ),
        ))
    }

    pub fn lift(x: Fr) -> Gt {
        Self::generator().pow(x)
    }

    pub fn rand<T: Rng>(rng: &mut T) -> Gt {
        Gt(ark_bls12_381::Fq12::rand(rng))
    }

    pub fn pow(&self, exp: Fr) -> Gt {
        k_ary(*self, exp.into_bigint())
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

impl Gt {
    fn square(&mut self) -> Gt {
        Gt(self.0.square())
    }
}

fn k_ary(x: Gt, s: BigInt<4>) -> Gt {
    let bytes = s.to_bytes_be();
    let mut nibbles = Vec::with_capacity(64);
    for b in bytes {
        nibbles.push((b >> 4) & 0xF);
        nibbles.push(b & 0xF);
    }

    // Precompute
    let mut lut = Vec::with_capacity(16);
    lut.push(Gt::one());
    lut.push(x);
    for i in 2..16 {
        lut.push(lut[i - 1] * x);
    }

    // Exponentiation
    let mut res: Gt = lut[nibbles[0] as usize];
    for n in nibbles[1..64].iter() {
        res = res.square().square().square().square();
        res *= lut[*n as usize];
    }
    res
}
