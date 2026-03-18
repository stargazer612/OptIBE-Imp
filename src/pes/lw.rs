use super::HIBEScheme;

use crate::curve::*;

pub struct MSK {
    alpha: Fr,
    b: Fr,
    b_0: Fr,
    b_1: Fr,
}

pub struct MPK {
    a: Gt,
    b_g1: G1,
    b_g2: G2,
    b_0_g1: G1,
    b_0_g2: G2,
    b_1_g1: G1,
    b_1_g2: G2,
}

pub struct USK {
    pub identity: Vec<String>,
    k: Vec<G2>,
    k_1: Vec<G2>,
    k_2: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    msg: Gt,
    c: G1,
    c_i: Vec<G1>,
    c_i_alt: Vec<G1>,
}

pub struct LW {}

impl LW {
    pub fn new() -> LW {
        Self {}
    }
}

impl HIBEScheme for LW {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        String::from("lw")
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let alpha = Fr::rand(&mut rng);
        let b = Fr::rand(&mut rng);
        let b_0 = Fr::rand(&mut rng);
        let b_1 = Fr::rand(&mut rng);
        let msk = MSK { alpha, b, b_0, b_1 };

        let bs_g1 = G1::batch_lift(&[b, b_0, b_1]);
        let bs_g2 = G2::batch_lift(&[b, b_0, b_1]);

        let mpk = MPK {
            a: Gt::lift(alpha),
            b_g1: bs_g1[0],
            b_g2: bs_g2[0],
            b_0_g1: bs_g1[1],
            b_0_g2: bs_g2[1],
            b_1_g1: bs_g1[2],
            b_1_g2: bs_g2[2],
        };

        (msk, mpk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let n_k = identity.len();
        assert!(n_k > 0);

        // We collect all values in one big vector to have a single invocation of `G2::batch_lift`
        let mut zps = Vec::with_capacity(3 * n_k);
        // randoms = zps[0 .. n_k-1]
        zps.extend_from_slice(&sample_fr(&mut rng, n_k));
        // lambdas = zps[n_k .. 2*n_k-1]
        zps.extend_from_slice(&share_secret(&mut rng, msk.alpha, n_k));
        // xids = zps[2*n_k .. 3*n_k-1]
        zps.extend_from_slice(&identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>());

        let (rs, tmp) = zps.split_at_mut(n_k);
        let (lambdas, xids) = tmp.split_at_mut(n_k);

        for i in 0..n_k {
            lambdas[i] += rs[i] * msk.b;
        }

        for i in 0..n_k {
            let xid = xids[i] * msk.b_1 + msk.b_0;
            xids[i] = rs[i] * xid;
        }

        let mut g2s = G2::batch_lift(&zps);

        let k_2 = g2s.split_off(2 * n_k);
        let k_1 = g2s.split_off(n_k);
        let k = g2s;

        USK {
            identity: identity,
            k,
            k_1,
            k_2,
        }
    }

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: Vec<String>) -> CT {
        let n_c = identity.len();
        assert!(n_c > 0);

        // We sample all randoms in one big vector to have a single invocation of `G2::batch_lift`
        let ss = sample_fr(&mut rng, n_c + 1);
        let s = ss[n_c];

        let mut c_i = Vec::with_capacity(n_c);
        for i in 0..n_c {
            let xid = hash_to_fr(&identity[i]);
            let res = G1::msm(
                &[mpk.b_g1, mpk.b_0_g1, mpk.b_1_g1],
                &[s, ss[i], xid * ss[i]],
            );
            c_i.push(res);
        }

        let mut c_i_alt = G1::batch_lift(&ss);
        let c = c_i_alt[n_c];
        c_i_alt.truncate(n_c);

        CT {
            identity: identity,
            msg: mpk.a.pow(s) * *msg,
            c,
            c_i,
            c_i_alt,
        }
    }

    fn delegate(&self, mut rng: impl Rng, mpk: &MPK, usk: &USK, identity_extension: String) -> USK {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        let mut new_identity = usk.identity.clone();
        new_identity.push(identity_extension.clone());

        let mut zps = sample_fr(&mut rng, 2 * n_k + 1);
        zps.push(Fr::zero());

        for i in n_k + 1..2 * n_k + 1 {
            let lambda = zps[i];
            zps[2 * n_k + 1] -= lambda;
        }

        let mut g2s = G2::batch_lift(&zps);
        let (rs_g2, lambdas_g2) = g2s.split_at_mut(n_k + 1);

        let rs = &zps[0..n_k + 1];

        let new_k = {
            let mut new_k = usk.k.clone();
            for i in 0..n_k {
                new_k[i] += rs_g2[i];
            }
            new_k.push(rs_g2[n_k]);
            new_k
        };

        let new_k1 = {
            let mut new_k1 = usk.k_1.clone();
            // There is an alternative implementation here which excludes lambdas from `G2::batch_lift`
            // and uses `G2::msm([g2, mpk.b_g2], [lambdas[i], rs[i]])` here.
            // Experiments show the current version is ~4 to 28% faster depending on hierarchy depth.
            for i in 0..n_k {
                new_k1[i] += lambdas_g2[i] + mpk.b_g2 * rs[i];
            }
            new_k1.push(lambdas_g2[n_k] + mpk.b_g2 * rs[n_k]);
            new_k1
        };

        let new_k2 = {
            let mut new_k2 = usk.k_2.clone();
            for i in 0..n_k {
                let xid = hash_to_fr(&new_identity[i]);
                new_k2[i] += G2::msm(&[mpk.b_0_g2, mpk.b_1_g2], &[rs[i], xid * rs[i]]);
            }
            let xid = hash_to_fr(&identity_extension);
            new_k2.push(G2::msm(
                &[mpk.b_0_g2, mpk.b_1_g2],
                &[rs[n_k], xid * rs[n_k]],
            ));
            new_k2
        };

        USK {
            identity: new_identity,
            k: new_k,
            k_1: new_k1,
            k_2: new_k2,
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

        g1s.push(ct.c);
        g2s.push(usk.k_1.iter().sum());

        for i in 0..n_k {
            g1s.push(-ct.c_i[i]);
            g2s.push(usk.k[i]);

            g1s.push(ct.c_i_alt[i]);
            g2s.push(usk.k_2[i]);
        }

        let result = multi_pairing(&g1s, &g2s);
        Some(ct.msg / result)
    }
}

fn sample_fr(mut rng: impl Rng, n: usize) -> Vec<Fr> {
    (0..n).map(|_| Fr::rand(&mut rng)).collect()
}

fn share_secret(mut rng: impl Rng, secret: Fr, n: usize) -> Vec<Fr> {
    let mut shares = sample_fr(&mut rng, n - 1);
    let sum = shares.iter().sum::<Fr>();
    shares.push(secret - sum);
    shares
}

fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let is_shorter = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    is_shorter && prefix_matches
}
