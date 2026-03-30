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

    fn decrypt(&self, usk: &Self::USK, ct: &Self::CT) -> Option<Gt>;

    fn delegate(
        &self,
        rng: impl Rng,
        mpk: &Self::MPK,
        usk: &Self::USK,
        identity_extension: String,
    ) -> Self::USK;
}

pub mod affine_mac;
pub mod affine_mac_levels1;
pub mod affine_mac_levels2;
pub mod bit_utils;
pub mod blake3;
pub mod curve;
pub mod field_utils;
pub mod hashing;
pub mod hibkem1;
pub mod hibkem2;
pub mod ibkem1;
pub mod ibkem2;
pub mod pes;
pub mod qanizk;
pub mod unbounded_affine_mac;
pub mod unbounded_hibe;

pub use affine_mac::*;
pub use affine_mac_levels1::*;
pub use affine_mac_levels2::*;
pub use bit_utils::*;
pub use blake3::*;
pub use field_utils::*;
pub use hashing::*;
pub use hibkem1::*;
pub use hibkem2::*;
pub use ibkem1::*;
pub use ibkem2::*;
pub use qanizk::*;
pub use unbounded_affine_mac::*;
pub use unbounded_hibe::*;
