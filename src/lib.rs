use rand::Rng;

use crate::curve::Gt;

pub trait IBEScheme {
    type MPK;
    type MSK;
    type USK;
    type CT;

    fn name(&self) -> String;

    fn setup(&self, rng: impl Rng) -> (Self::MSK, Self::MPK);

    fn keygen(&self, rng: impl Rng, msk: &Self::MSK, identity: String) -> Self::USK;

    fn encrypt(&self, rng: impl Rng, mpk: &Self::MPK, identity: String) -> (Self::CT, Gt);

    fn decrypt(&self, usk: &Self::USK, ct: &Self::CT) -> Option<Gt>;
}

pub trait HIBEScheme {
    type MPK;
    type MSK;
    type USK;
    type CT;

    fn name(&self) -> String;

    fn setup(&self, rng: impl Rng) -> (Self::MSK, Self::MPK);

    fn keygen(&self, rng: impl Rng, msk: &Self::MSK, identity: Vec<String>) -> Self::USK;

    fn encrypt(&self, rng: impl Rng, mpk: &Self::MPK, identity: Vec<String>) -> (Self::CT, Gt);

    fn decrypt(&self, mpk: &Self::MPK, usk: &Self::USK, ct: &Self::CT) -> Option<Gt>;

    fn delegate(
        &self,
        rng: impl Rng,
        mpk: &Self::MPK,
        usk: &Self::USK,
        identity_extension: String,
    ) -> Self::USK;
}

pub mod _excluded;

pub mod nd_math;

pub mod blake3;
pub mod curve;
pub mod field_utils;

pub mod idealized;
pub mod standard;
