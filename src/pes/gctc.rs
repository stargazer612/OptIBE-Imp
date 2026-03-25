use std::cmp::min;

use super::HIBEScheme;
use super::utils::*;

use crate::curve::*;

pub struct MSK {
    alpha: Fr,
    b_i: Vec<Fr>, // includes b at index 0
}

pub struct MPK {
    a: Gt,
    b_i_g1: Vec<G1>, // includes g1^b at index 0
    b_i_g2: Vec<G2>, // includes g2^b at index 0
}

pub struct USK {
    pub identity: Vec<String>,
    k_1: G2,
    k_2_l: Vec<G2>,
    k_l: Vec<G2>,
    k_3_i: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    msg: Gt,
    c_l: Vec<G1>,
    c_l_alt: Vec<G1>,
}

pub struct GCTC {
    pub l: usize, // partition size
}

impl GCTC {
    pub fn new(l: usize) -> GCTC {
        Self { l }
    }
}

impl HIBEScheme for GCTC {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        format!("gctc(l={})", self.l)
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let alpha = Fr::rand(&mut rng);
        let b_i = sample_fr(&mut rng, self.l + 2);
        let bs_g1 = G1::batch_lift(&b_i);
        let bs_g2 = G2::batch_lift(&b_i);

        let msk = MSK { alpha, b_i };

        let mpk = MPK {
            a: Gt::lift(alpha),
            b_i_g1: bs_g1,
            b_i_g2: bs_g2,
        };

        (msk, mpk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let n_k = identity.len();
        assert!(n_k > 0);

        let m_k = n_k.div_ceil(self.l);

        let b = msk.b_i[0];
        let b_0 = msk.b_i[1];
        let b_i = &msk.b_i[2..];

        // We collect all values in one big vector to have a single invocation of `G2::batch_lift`
        let cap = 1 + m_k + m_k + (self.l * m_k - n_k);
        let mut zps = Vec::with_capacity(cap);
        // rs = zps[0 .. m_k-1]
        zps.extend_from_slice(&sample_fr(&mut rng, m_k));

        let mut r_sum = Fr::zero();
        for r in zps[0..m_k].iter() {
            r_sum += r;
        }

        // zps[m_k] = k_1
        zps.push(msk.alpha + b * r_sum);

        let xids = identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>();

        // zps[m_k + 1 .. 2*m_k] = k_2_l
        for (i, (l, h)) in chunks(n_k, self.l) {
            let r = zps[i];
            let mut sum = b_0;
            for j in l..h {
                let xid = xids[j];
                let b = b_i[j % self.l];
                sum += b * xid;
            }
            zps.push(r * sum);
        }

        // zps[2*m_k + 1 .. ] = k_3_i
        let r = zps[m_k - 1];
        for i in n_k..n_k + cap {
            let b = b_i[i % self.l];
            zps.push(r * b);
        }

        let g2s = G2::batch_lift(&zps);

        let k_l = Vec::from(&g2s[0..m_k]);
        let k_1 = g2s[m_k];
        let k_2_l = Vec::from(&g2s[m_k + 1..2 * m_k + 1]);
        let k_3_i = Vec::from(&g2s[2 * m_k + 1..]);

        USK {
            identity,
            k_1,
            k_2_l,
            k_l,
            k_3_i,
        }
    }

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: Vec<String>) -> CT {
        let n_c = identity.len();
        assert!(n_c > 0);

        let m_c = n_c.div_ceil(self.l);

        let ss = sample_fr(&mut rng, m_c + 1);
        let c_l_alt = G1::batch_lift(&ss);

        let s = ss[0];
        let ss = &ss[1..];

        let xids = identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>();

        let mut c_l = Vec::with_capacity(m_c);
        let b = mpk.b_i_g1[0];
        let b_0 = mpk.b_i_g1[1];
        let bs = &mpk.b_i_g1[2..];

        let tmp = b * s;
        for (i, (l, h)) in chunks(n_c, self.l) {
            let mut s_xids = Vec::with_capacity(self.l + 1);
            let mut bs_unrolled = Vec::with_capacity(self.l + 1);

            s_xids.push(ss[i]);
            bs_unrolled.push(b_0);

            for j in l..h {
                s_xids.push(xids[j] * ss[i]);
                bs_unrolled.push(bs[j % self.l]);
            }
            let c = G1::msm(&bs_unrolled, &s_xids);
            c_l.push(tmp + c);
        }

        CT {
            identity,
            msg: mpk.a.pow(s) * *msg,
            c_l,
            c_l_alt,
        }
    }

    fn delegate(&self, mut rng: impl Rng, mpk: &MPK, usk: &USK, identity_extension: String) -> USK {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        let m_k = n_k.div_ceil(self.l);

        let rs = sample_fr(&mut rng, m_k + 1);

        let mut new_identity = usk.identity.clone();
        new_identity.push(identity_extension.clone());

        if n_k + 1 <= self.l * m_k {
            let mut b_prime_sum = G2::zero();
            for l in 0..m_k {
                b_prime_sum += mpk.b_i_g2[0] * rs[l];
            }
            let new_k_1 = usk.k_1 + b_prime_sum;

            let xids = new_identity
                .iter()
                .map(|id| hash_to_fr(id))
                .collect::<Vec<_>>();

            let mut new_k_2_l = usk.k_2_l.clone();
            let b_0 = mpk.b_i_g2[1];
            let b_i = &mpk.b_i_g2[2..];
            for (i, (l, h)) in chunks(n_k, self.l) {
                let r = rs[i];
                let mut tmp = b_0;
                for j in l..h {
                    let b = b_i[j % self.l];
                    let xid = xids[j];
                    tmp += b * xid;
                }
                new_k_2_l[i] += tmp * r;
            }

            let xid = xids[n_k];
            new_k_2_l[m_k - 1] += usk.k_3_i[0] * xid;
            new_k_2_l[m_k - 1] += b_i[n_k % self.l] * xid * rs[m_k - 1];

            let mut new_k_l = usk.k_l.clone();
            for l in 0..m_k {
                new_k_l[l] += G2::lift(rs[l]);
            }

            let mut new_k_3_i: Vec<G2> = usk.k_3_i.clone().into_iter().skip(1).collect();
            let r = rs[m_k - 1];
            let mut i = n_k + 1;
            for j in 0..new_k_3_i.len() {
                let tmp = b_i[i % self.l] * r;
                new_k_3_i[j] += tmp;
                i += 1;
            }

            USK {
                identity: new_identity,
                k_1: new_k_1,
                k_2_l: new_k_2_l,
                k_l: new_k_l,
                k_3_i: new_k_3_i,
            }
        } else {
            let mut b_prime_sum = G2::zero();
            for l in 0..m_k + 1 {
                b_prime_sum += mpk.b_i_g2[0] * rs[l];
            }
            let new_k_1 = usk.k_1 + b_prime_sum;

            let xids = new_identity
                .iter()
                .map(|id| hash_to_fr(id))
                .collect::<Vec<_>>();

            let mut new_k_2_l = usk.k_2_l.clone();
            let b_0 = mpk.b_i_g2[1];
            let b_i = &mpk.b_i_g2[2..];
            for (i, (l, h)) in chunks(n_k, self.l) {
                let r = rs[i];
                let mut tmp = b_0;
                for j in l..h {
                    let b = b_i[j % self.l];
                    let xid = xids[j];
                    tmp += b * xid;
                }
                new_k_2_l[i] += tmp * r;
            }

            let xid = xids[n_k];
            let r = rs[m_k];
            let tmp = (b_0 + b_i[0] * xid) * r;
            new_k_2_l.push(tmp);

            let mut new_k_l = usk.k_l.clone();
            for l in 0..m_k {
                new_k_l[l] += G2::lift(rs[l]);
            }
            new_k_l.push(G2::lift(rs[m_k]));

            let cap = self.l - 1;
            let mut new_k_3_i = Vec::with_capacity(cap);
            let r = rs[m_k];
            for i in 1..self.l {
                new_k_3_i.push(b_i[i] * r);
            }

            USK {
                identity: new_identity,
                k_1: new_k_1,
                k_2_l: new_k_2_l,
                k_l: new_k_l,
                k_3_i: new_k_3_i,
            }
        }
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        let n_c = ct.identity.len();
        let m_k = n_k.div_ceil(self.l);

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        let n_k_prime = min(n_c, self.l * m_k);
        let mut k_2_l = usk.k_2_l.clone();
        let diff = n_k_prime - n_k;
        if diff > 0 {
            // we need to do ad-hoc delegation
            let xids = ct.identity[n_k..n_k + diff]
                .iter()
                .map(|id| hash_to_fr(id))
                .collect::<Vec<_>>();
            let k_3s = &usk.k_3_i[0..diff];
            k_2_l[m_k - 1] += G2::msm(&k_3s, &xids);
        }

        let mut g1s = Vec::with_capacity(2 * m_k + 1);
        g1s.push(ct.c_l_alt[0]);
        for l in 0..m_k {
            g1s.push(-ct.c_l[l]);
        }
        g1s.extend_from_slice(&ct.c_l_alt[1..m_k + 1]);

        let mut g2s = Vec::with_capacity(2 * m_k + 1);
        g2s.push(usk.k_1);
        g2s.extend_from_slice(&usk.k_l[0..m_k]);
        g2s.extend_from_slice(&k_2_l[0..m_k]);

        let result = multi_pairing(&g1s, &g2s);
        Some(ct.msg / result)
    }
}
