use crate::IBEScheme;
use crate::curve::*;

pub struct MSK {
    alpha: Fr,
}

pub struct MPK {
    a: Gt,
}

pub struct USK {
    pub identity: String,
    r: G2,
    k: G1,
}

pub struct CT {
    pub identity: String,
    s: G2,
    c: G1,
}

pub struct BF {}

impl Default for BF {
    fn default() -> Self {
        Self::new()
    }
}

impl BF {
    pub fn new() -> BF {
        Self {}
    }
}

impl IBEScheme for BF {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        String::from("bf")
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let alpha = Fr::rand(&mut rng);
        let msk = MSK { alpha };

        let mpk = MPK { a: Gt::lift(alpha) };

        (msk, mpk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: String) -> USK {
        let r = Fr::rand(&mut rng);
        let bid = hash_to_g1(&identity);
        let k = G1::msm(&[G1::generator(), bid], &[msk.alpha, r]);

        USK {
            identity,
            r: G2::lift(r),
            k,
        }
    }

    fn encrypt(&self, mut rng: impl Rng, mpk: &MPK, identity: String) -> (CT, Gt) {
        let s = Fr::rand(&mut rng);
        let bid = hash_to_g1(&identity);

        let ct = CT {
            identity,
            s: G2::lift(s),
            c: bid * s,
        };
        (ct, mpk.a.pow(s))
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        if usk.identity != ct.identity {
            return None;
        }

        let result = multi_pairing(&[usk.k, -ct.c], &[ct.s, usk.r]);
        Some(result)
    }
}
