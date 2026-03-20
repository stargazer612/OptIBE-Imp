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
    k_mod: Vec<G2>,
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

        let rs = sample_fr(&mut rng, m_k);

        let b = msk.b_i[0];
        let b_0 = msk.b_i[1];
        let b_i = &msk.b_i[2..];

        let mut r_sum = Fr::zero();
        for r in rs.iter() {
            r_sum += r;
        }
        let k_1 = G2::lift(msk.alpha + b * r_sum);

        let xids = identity.iter().map(|id| hash_to_fr(id)).collect::<Vec<_>>();

        let k_l = G2::batch_lift(&rs);

        let mut k_2_l = Vec::with_capacity(m_k);
        for (i, (l, h)) in chunks(n_k, self.l) {
            let r = rs[i];
            let mut sum = b_0;
            for j in l..h {
                let xid = xids[j];
                let b = b_i[j % self.l];
                sum += b * xid;
            }
            k_2_l.push(r * sum);
        }
        let k_2_l = G2::batch_lift(&k_2_l);

        let cap = self.l * m_k - n_k;
        let mut k_mod = Vec::with_capacity(cap);
        let r = rs[m_k - 1];
        for i in n_k..n_k + cap {
            let b = b_i[i % self.l];
            k_mod.push(r * b);
        }
        let k_mod = G2::batch_lift(&k_mod);

        USK {
            identity,
            k_1,
            k_2_l,
            k_l,
            k_mod,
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

        for (i, (l, h)) in chunks(n_c, self.l) {
            let mut c = b_0;
            for j in l..h {
                let xid = xids[j];
                c += bs[j % self.l] * xid;
            }
            c_l.push(b * s + c * ss[i]);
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
            new_k_2_l[m_k - 1] += usk.k_mod[0] * xid;
            new_k_2_l[m_k - 1] += b_i[n_k % self.l] * xid * rs[m_k - 1];

            let mut new_k_l = usk.k_l.clone();
            for l in 0..m_k {
                new_k_l[l] += G2::lift(rs[l]);
            }

            let mut new_k_mod: Vec<G2> = usk.k_mod.clone().into_iter().skip(1).collect();
            let r = rs[m_k - 1];
            let mut i = n_k + 1;
            for j in 0..new_k_mod.len() {
                let tmp = b_i[i % self.l] * r;
                new_k_mod[j] += tmp;
                i += 1;
            }

            USK {
                identity: new_identity,
                k_1: new_k_1,
                k_2_l: new_k_2_l,
                k_l: new_k_l,
                k_mod: new_k_mod,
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
            let mut new_k_mod = Vec::with_capacity(cap);
            let r = rs[m_k];
            for i in 1..self.l {
                new_k_mod.push(b_i[i] * r);
            }

            USK {
                identity: new_identity,
                k_1: new_k_1,
                k_2_l: new_k_2_l,
                k_l: new_k_l,
                k_mod: new_k_mod,
            }
        }
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        let n_k = usk.identity.len();
        assert!(n_k > 0);

        let n_c = ct.identity.len();
        let m_k = n_k.div_ceil(self.l);
        let m_c = n_c.div_ceil(self.l);

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        // Delegation is only required if
        // 1) n_c > n_k and
        // 2) user identity has a partially filled partition (i.e. n_k % l != 0)
        let mut k_2_l = usk.k_2_l.clone();
        if n_k < n_c && n_k % self.l != 0 {
            let x_k = n_k % self.l;
            let x_c;
            if m_c - m_k >= 1 {
                // Example (l=3):
                // user_id: A.B.C|D
                // ct_id: A.B.C|D.E.F|G
                // extension: A.B.C|D -> A.B.C|D.E.F
                x_c = self.l;
            } else if n_c % self.l == 0 {
                // Example (l=3):
                // user_id: A
                // ct_id: A.B.C
                // extension: A -> A.B.C
                x_c = self.l;
            } else {
                // Example (l=3):
                // user_id: A.B
                // ct_id: A.B.C
                // extension: A.B -> A.B.C
                x_c = n_c % self.l;
            }
            let diff = x_c - x_k;
            let mut j = 0;
            for i in n_k..n_k + diff {
                let xid = hash_to_fr(&ct.identity[i]);
                k_2_l[m_k - 1] += usk.k_mod[j] * xid;
                j += 1;
            }
        }

        let mut g1s = Vec::with_capacity(2 * m_k + 1);
        let mut g2s = Vec::with_capacity(2 * m_k + 1);

        g1s.push(ct.c_l_alt[0]);
        g2s.push(usk.k_1);

        for l in 0..m_k {
            g1s.push(-ct.c_l[l]);
            g2s.push(usk.k_l[l]);

            g1s.push(ct.c_l_alt[l + 1]); // skip first entry which is already used above
            g2s.push(k_2_l[l]);
        }

        let result = multi_pairing(&g1s, &g2s);
        Some(ct.msg / result)
    }
}
