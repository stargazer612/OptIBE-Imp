use super::HIBEScheme;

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
    msg: Gt,
    c: G2,
    c_i: Vec<G1>,
}

pub struct ALOSTW {}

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

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: Vec<String>) -> CT {
        let n_c = identity.len();
        assert!(n_c > 0);

        let s = sample_fr(&mut rng, 1)[0];
        let c_i = identity
            .iter()
            .enumerate()
            .map(|(n, id)| hash_common_var(id, n) * s)
            .collect::<Vec<_>>();
        let c = G2::lift(s);

        CT {
            identity,
            msg: mpk.a.pow(s) * *msg,
            c,
            c_i,
        }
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

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        let mut g1s: Vec<G1> = Vec::with_capacity(n_k + 1);
        let mut g2s: Vec<G2> = Vec::with_capacity(n_k + 1);

        g1s.push(usk.k);
        g2s.push(ct.c);

        for i in 0..n_k {
            g1s.push(-ct.c_i[i]);
            g2s.push(usk.k_i[i]);
        }

        let result = multi_pairing(&g1s, &g2s);
        Some(ct.msg / result)
    }
}

fn sample_fr(mut rng: impl Rng, n: usize) -> Vec<Fr> {
    (0..n).map(|_| Fr::rand(&mut rng)).collect()
}

fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let is_shorter = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    is_shorter && prefix_matches
}

fn hash_common_var(arg: &str, idx: usize) -> G1 {
    const DOMAIN_SEP: &str = "$";
    let mut hash_arg = String::new();
    hash_arg += arg;
    hash_arg += &DOMAIN_SEP;
    hash_arg += &idx.to_string();
    hash_to_g1(&hash_arg)
}
