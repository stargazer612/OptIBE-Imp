use super::IBEScheme;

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
    msg: Gt,
    s: G1,
    c: G1,
}

pub struct BB {}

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

        let bs = G1::batch_mul(G1::generator(), &[b_0, b_1]);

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

        let ps = G2::batch_mul(
            G2::generator(),
            &[r, msk.alpha + r * (msk.b_0 + xid * msk.b_1)],
        );

        USK {
            identity: identity,
            r: ps[0],
            k: ps[1],
        }
    }

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: String) -> CT {
        let s = Fr::rand(&mut rng);
        let xid = hash_to_fr(&identity);
        let c = G1::msm(&[mpk.b_0, mpk.b_1], &[s, s * xid]);

        CT {
            identity: identity,
            msg: mpk.a.pow(s) * *msg,
            s: G1::lift(s),
            c,
        }
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        if &usk.identity != &ct.identity {
            return None;
        }

        let result = multi_pairing(&[ct.s, -ct.c], &[usk.k, usk.r]);
        Some(ct.msg / result)
    }
}
