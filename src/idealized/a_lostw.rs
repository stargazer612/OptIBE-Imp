use super::utils::*;

use crate::HIBEScheme;
use crate::curve::*;

pub struct MSK {
    alpha: Fr,
}

pub struct MPK {
    a: Gt,
}

pub struct USK {
    pub identity: Vec<String>,
    k: G1,
    k_i: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    c: G2,
    c_i: Vec<G1>,
}

pub struct ALOSTW {}

impl Default for ALOSTW {
    fn default() -> Self {
        Self::new()
    }
}

impl ALOSTW {
    pub fn new() -> ALOSTW {
        Self {}
    }
}

impl HIBEScheme for ALOSTW {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        String::from("a_lostw")
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let alpha = Fr::rand(&mut rng);
        let msk = MSK { alpha };

        let mpk = MPK { a: Gt::lift(alpha) };

        (msk, mpk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let n_k = identity.len();
        assert!(n_k > 0);

        let rs = sample_fr(&mut rng, n_k);

        let ids = identity
            .iter()
            .enumerate()
            .map(|(n, id)| hash_common_var(id, n))
            .collect::<Vec<_>>();
        let k = G1::lift(msk.alpha) + G1::msm(&ids, &rs);

        let k_i = G2::batch_lift(&rs);

        USK { identity, k, k_i }
    }

    fn encrypt(&self, mut rng: impl Rng, mpk: &MPK, identity: Vec<String>) -> (CT, Gt) {
        let n_c = identity.len();
        assert!(n_c > 0);

        let s = Fr::rand(&mut rng);
        let c_i = identity
            .iter()
            .enumerate()
            .map(|(n, id)| hash_common_var(id, n) * s)
            .collect::<Vec<_>>();
        let c = G2::lift(s);

        let ct = CT { identity, c, c_i };
        (ct, mpk.a.pow(s))
    }

    fn delegate(
        &self,
        mut rng: impl Rng,
        _mpk: &MPK, // not needed, but kept for trait compliance
        usk: &USK,
        identity_extension: String,
    ) -> USK {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        let mut new_identity = usk.identity.clone();
        new_identity.push(identity_extension.clone());

        let rs = sample_fr(&mut rng, n_k + 1);

        let ids = new_identity
            .iter()
            .enumerate()
            .map(|(n, id)| hash_common_var(id, n))
            .collect::<Vec<_>>();
        let new_k = usk.k + G1::msm(&ids, &rs);

        let rs_g2 = G2::batch_lift(&rs);

        let mut new_k_i = usk
            .k_i
            .iter()
            .enumerate()
            .map(|(n, k)| k + rs_g2[n])
            .collect::<Vec<_>>();
        new_k_i.push(rs_g2[n_k]);

        USK {
            identity: new_identity,
            k: new_k,
            k_i: new_k_i,
        }
    }

    fn decrypt(&self, _mpk: &MPK, usk: &USK, ct: &CT) -> Option<Gt> {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        let mut g1s: Vec<G1> = Vec::with_capacity(n_k + 1);
        g1s.push(usk.k);
        for i in 0..n_k {
            g1s.push(-ct.c_i[i]);
        }

        let mut g2s: Vec<G2> = Vec::with_capacity(n_k + 1);
        g2s.push(ct.c);
        g2s.extend_from_slice(&usk.k_i[0..n_k]);

        let result = multi_pairing(&g1s, &g2s);
        Some(result)
    }
}

fn hash_common_var(arg: &str, idx: usize) -> G1 {
    const DOMAIN_SEP: &str = "$";
    let mut hash_arg = String::new();
    hash_arg += arg;
    hash_arg += DOMAIN_SEP;
    hash_arg += &idx.to_string();
    hash_to_g1(&hash_arg)
}
