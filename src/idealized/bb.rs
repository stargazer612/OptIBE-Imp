use crate::IBEScheme;
use crate::curve::*;

pub struct MSK {
    alpha: Fr,
    b_0: Fr,
    b_1: Fr,
}

pub struct MPK {
    a: Gt,
    b_0: G1,
    b_1: G1,
}

pub struct USK {
    pub identity: String,
    r: G2,
    k: G2,
}

pub struct CT {
    pub identity: String,
    s: G1,
    c: G1,
}

pub struct BB {}

impl Default for BB {
    fn default() -> Self {
        Self::new()
    }
}

impl BB {
    pub fn new() -> BB {
        Self {}
    }
}

impl IBEScheme for BB {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        String::from("bb")
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let alpha = Fr::rand(&mut rng);
        let b_0 = Fr::rand(&mut rng);
        let b_1 = Fr::rand(&mut rng);
        let msk = MSK { alpha, b_0, b_1 };

        let bs = G1::batch_lift(&[b_0, b_1]);

        let mpk = MPK {
            a: Gt::lift(alpha),
            b_0: bs[0],
            b_1: bs[1],
        };

        (msk, mpk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: String) -> USK {
        let r = Fr::rand(&mut rng);
        let xid = hash_to_fr(&identity);

        let ps = G2::batch_lift(&[r, msk.alpha + r * (msk.b_0 + xid * msk.b_1)]);

        USK {
            identity,
            r: ps[0],
            k: ps[1],
        }
    }

    fn encrypt(&self, mut rng: impl Rng, mpk: &MPK, identity: String) -> (CT, Gt) {
        let s = Fr::rand(&mut rng);
        let xid = hash_to_fr(&identity);
        let c = G1::msm(&[mpk.b_0, mpk.b_1], &[s, s * xid]);

        let ct = CT {
            identity,
            s: G1::lift(s),
            c,
        };
        (ct, mpk.a.pow(s))
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        if usk.identity != ct.identity {
            return None;
        }

        let result = multi_pairing(&[ct.s, -ct.c], &[usk.k, usk.r]);
        Some(result)
    }
}
