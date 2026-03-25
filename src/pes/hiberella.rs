use std::cmp::min;

use super::HIBEScheme;
use super::utils::*;

use crate::curve::*;

pub struct MSK {
    alpha: Fr,
}

pub struct MPK {
    a: Gt,
}

pub struct USK {
    pub identity: Vec<String>,
    k_1: G1,
    k_2_i: Vec<G1>,
    k_3_l: Vec<G1>,
    k_check: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    msg: Gt,
    c_check: G2,
    c_l: Vec<G1>,
}

pub struct Hiberella {
    pub l_k: usize, // outer/key partition size
    pub l_c: usize, // inner/ct partition size
}

impl Hiberella {
    pub fn new(l_k: usize, l_c: usize) -> Hiberella {
        assert!(l_k > 0);
        assert!(l_c > 0);
        assert!(l_k % l_c == 0);
        Self { l_k, l_c }
    }
}

impl HIBEScheme for Hiberella {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        format!("hiberella(l_k={}, l_c={})", self.l_k, self.l_c)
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

        let l_k = self.l_k;
        let l_c = self.l_c;
        let m_k = n_k.div_ceil(l_k);
        let m_hat_k = n_k.div_ceil(l_c);
        let num_bs = l_k * m_k;
        let num_b_primes = (m_k * l_k) / l_c;

        let rs = sample_fr(&mut rng, m_k);
        let xids = identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>();
        let bs = (0..num_bs).map(|i| hash_b(i)).collect::<Vec<_>>();
        let b_primes = (0..num_b_primes)
            .map(|i| hash_b_prime(i))
            .collect::<Vec<_>>();

        let mut sums = Vec::with_capacity(m_k);
        for (_, (l, h)) in chunks(n_k, l_k) {
            let mut sum = G1::zero();
            for j in 0..(h - l).div_ceil(l_c) {
                sum += b_primes[l / l_c + j];
            }
            sum += G1::msm(&bs[l..h], &xids[l..h]);
            sums.push(sum);
        }
        let k_1 = G1::lift(msk.alpha) + G1::msm(&sums, &rs);

        let r = rs[m_k - 1];
        let k_2_i = bs[n_k..].iter().map(|b| b * r).collect::<Vec<_>>();
        let k_3_l = b_primes[m_hat_k..]
            .iter()
            .map(|b| b * r)
            .collect::<Vec<_>>();

        let k_check = G2::batch_lift(&rs);

        USK {
            identity,
            k_1,
            k_2_i,
            k_3_l,
            k_check,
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

        let xids = new_identity
            .iter()
            .map(|id| hash_to_fr(id))
            .collect::<Vec<_>>();

        let l_k = self.l_k;
        let l_c = self.l_c;
        let m_k = n_k.div_ceil(l_k);
        let same_primary_bucket = n_k + 1 <= l_k * m_k;
        let same_secondary_bucket = n_k + 1 <= l_c * n_k.div_ceil(l_c);

        if same_primary_bucket {
            let m_k = (n_k + 1).div_ceil(l_k);
            let num_bs = l_k * m_k;
            let num_b_primes = (m_k * l_k) / l_c;

            let rs = sample_fr(&mut rng, m_k);
            let bs = (0..num_bs).map(|i| hash_b(i)).collect::<Vec<_>>();
            let b_primes = (0..num_b_primes)
                .map(|i| hash_b_prime(i))
                .collect::<Vec<_>>();

            let mut new_k_1 = usk.k_1 + usk.k_2_i[0] * xids[n_k];
            let mut sums = Vec::with_capacity(m_k);
            for (_, (l, h)) in chunks(n_k + 1, l_k) {
                let mut sum = G1::zero();
                for j in 0..(h - l).div_ceil(l_c) {
                    sum += b_primes[l / l_c + j];
                }
                sum += G1::msm(&bs[l..h], &xids[l..h]);
                sums.push(sum);
            }
            new_k_1 += G1::msm(&sums, &rs);
            if !same_secondary_bucket {
                new_k_1 += usk.k_3_l[0];
            }

            let r = rs[m_k - 1];
            let new_k_2_i = bs[n_k + 1..]
                .iter()
                .zip(usk.k_2_i[1..].iter())
                .map(|(b, k)| k + b * r)
                .collect::<Vec<_>>();

            let (offset_k_3_l, offset_b_primes) = if same_secondary_bucket {
                (0, n_k.div_ceil(l_c))
            } else {
                (1, n_k.div_ceil(l_c) + 1)
            };
            let new_k_3_l = b_primes[offset_b_primes..]
                .iter()
                .zip(usk.k_3_l[offset_k_3_l..].iter())
                .map(|(b, k)| k + b * r)
                .collect::<Vec<_>>();

            let rs_g2 = G2::batch_lift(&rs);
            let new_k_check = usk
                .k_check
                .iter()
                .enumerate()
                .map(|(i, k)| k + rs_g2[i])
                .collect::<Vec<_>>();

            USK {
                identity: new_identity.clone(),
                k_1: new_k_1,
                k_2_i: new_k_2_i,
                k_3_l: new_k_3_l,
                k_check: new_k_check,
            }
        } else {
            let m_k = (n_k + 1).div_ceil(l_k);
            let m_hat_k = (n_k + 1).div_ceil(l_c);

            let num_bs = l_k * m_k;
            let num_b_primes = (m_k * l_k) / l_c;

            let rs = sample_fr(&mut rng, m_k);
            let bs = (0..num_bs).map(|i| hash_b(i)).collect::<Vec<_>>();
            let b_primes = (0..num_b_primes)
                .map(|i| hash_b_prime(i))
                .collect::<Vec<_>>();

            let mut sums = Vec::with_capacity(m_k);
            for (_, (l, h)) in chunks(n_k + 1, l_k) {
                let mut sum = G1::zero();
                for j in 0..(h - l).div_ceil(l_c) {
                    sum += b_primes[l / l_c + j];
                }
                sum += G1::msm(&bs[l..h], &xids[l..h]);
                sums.push(sum);
            }
            let new_k_1 = usk.k_1 + G1::msm(&sums, &rs);

            let r = rs[m_k - 1];
            let new_k_2_i = bs[n_k + 1..].iter().map(|b| b * r).collect::<Vec<_>>();
            let new_k_3_l = b_primes[m_hat_k..]
                .iter()
                .map(|b| b * r)
                .collect::<Vec<_>>();

            let rs_g2 = G2::batch_lift(&rs);
            let mut new_k_check = usk
                .k_check
                .iter()
                .enumerate()
                .map(|(i, k)| k + rs_g2[i])
                .collect::<Vec<_>>();
            new_k_check.push(rs_g2[m_k - 1]);

            USK {
                identity: new_identity.clone(),
                k_1: new_k_1,
                k_2_i: new_k_2_i,
                k_3_l: new_k_3_l,
                k_check: new_k_check,
            }
        }
    }

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: Vec<String>) -> CT {
        let n_c = identity.len();
        assert!(n_c > 0);

        let l_c = self.l_c;
        let m_c = n_c.div_ceil(l_c);

        let s = Fr::rand(&mut rng);
        let c_check = G2::lift(s);

        let num_bs = n_c;
        let num_b_primes = m_c;
        let xids = identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>();
        let bs = (0..num_bs).map(|i| hash_b(i)).collect::<Vec<_>>();
        let b_primes = (0..num_b_primes)
            .map(|i| hash_b_prime(i))
            .collect::<Vec<_>>();

        let mut c_l = Vec::with_capacity(m_c);
        for (i, (l, h)) in chunks(n_c, l_c) {
            let tmp = b_primes[i] + G1::msm(&bs[l..h], &xids[l..h]);
            c_l.push(tmp * s);
        }

        CT {
            identity,
            msg: mpk.a.pow(s) * *msg,
            c_check,
            c_l,
        }
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        let n_k = usk.identity.len();
        let n_c = ct.identity.len();
        assert!(n_k > 0);
        assert!(n_c > 0);

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        let l_k = self.l_k;
        let l_c = self.l_c;
        let m_hat_k = n_k.div_ceil(l_c);
        let n_k_prime = min(n_c, l_c * m_hat_k);

        let diff = n_k_prime - n_k;
        let k_1 = if diff > 0 {
            // we need to do ad-hoc delegation
            let k_2_s = &usk.k_2_i[..diff];
            let xids = ct.identity[n_k..n_k + diff]
                .iter()
                .map(|id| hash_to_fr(id))
                .collect::<Vec<_>>();
            usk.k_1 + G1::msm(k_2_s, &xids)
        } else {
            usk.k_1
        };

        let cap = usk.k_check.len() + 1;

        let mut g1s: Vec<G1> = Vec::with_capacity(cap);
        g1s.push(k_1);
        for (_, (l, h)) in chunks(n_k_prime, l_k) {
            let mut c = G1::zero();
            for j in 0..(h - l).div_ceil(l_c) {
                c += ct.c_l[l / l_c + j];
            }
            g1s.push(-c);
        }

        let mut g2s: Vec<G2> = Vec::with_capacity(cap);
        g2s.push(ct.c_check);
        g2s.extend_from_slice(&usk.k_check);

        let result = multi_pairing(&g1s, &g2s);
        Some(ct.msg / result)
    }
}

fn hash_b(i: usize) -> G1 {
    hash_common_var(1, i)
}

fn hash_b_prime(l: usize) -> G1 {
    hash_common_var(2, l)
}

fn hash_common_var(x: usize, y: usize) -> G1 {
    const DOMAIN_SEP: &str = "$";
    let mut hash_arg = String::new();
    hash_arg += &y.to_string();
    hash_arg += &DOMAIN_SEP;
    hash_arg += &x.to_string();
    hash_to_g1(&hash_arg)
}
