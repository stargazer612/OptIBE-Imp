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
    k_check: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    msg: Gt,
    c_check: G2,
    c_l: Vec<G1>,
}

pub struct Hiberella {
    pub l_k: usize, // outer partition size
    pub l_c: usize, // inner partition size
}

impl Hiberella {
    pub fn new(l_k: usize, l_c: usize) -> Hiberella {
        assert!(l_k % l_c == 0);
        // println!("Hiberella(l_k={}, l_c={})\n", l_k, l_c);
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

        // println!("usk.id: {}", identity.clone().join("."));

        let m_k = n_k.div_ceil(self.l_k);
        let rs = sample_fr(&mut rng, m_k);

        let mut k_1 = G1::lift(msk.alpha);
        // println!("alpha");
        for (i, (l, h)) in chunks(n_k, self.l_k) {
            // print!(" + r_{}", i);
            let r = rs[i];
            // print!("(");
            let mut sum = G1::zero();
            for j in 0..(h - l).div_ceil(self.l_c) {
                let idx = l / self.l_c + j;
                let b_prime_l = hash_b_prime(idx);
                sum += b_prime_l;
                if j > 0 {
                    // print!(" + ");
                }
                // print!("b'_{}", l / self.l_c + j);
            }
            for j in l..h {
                let b_i = hash_b(j);
                let xid = hash_to_fr(&identity[j]);

                sum += b_i * xid;

                // print!(" + b_{}*x_{}", j, identity[j]);
            }
            k_1 += sum * r;
            // println!(")");
        }
        // println!("");

        let cap = self.l_k * m_k - n_k;
        let r = rs[m_k - 1];
        let mut k_2_i = Vec::with_capacity(cap);

        for i in n_k..self.l_k * m_k {
            let b_i = hash_b(i);
            k_2_i.push(b_i * r);
            // println!("k_(2,{}) = r_{}*b_{}", i, m_k, i);
        }

        let k_check = G2::batch_lift(&rs);

        USK {
            identity,
            k_1,
            k_2_i,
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
        todo!("implement me")
    }

    fn encrypt(&self, mut rng: impl Rng, msg: &Gt, mpk: &MPK, identity: Vec<String>) -> CT {
        let n_c = identity.len();
        assert!(n_c > 0);

        // println!("ct.id: {}", identity.clone().join("."));

        let m_c = n_c.div_ceil(self.l_c);

        let s = Fr::rand(&mut rng);
        let c_check = G2::lift(s);

        let mut c_l = Vec::with_capacity(m_c);
        for (i, (l, h)) in chunks(n_c, self.l_c) {
            // print!("c_{} = s*(", i);
            let mut acc = hash_b_prime(i);
            // print!("b'_{}", i);
            for j in l..h {
                let b = hash_b(j);
                // print!(" + b_{}*x_{}", j, identity[j]);
                let xid = hash_to_fr(&identity[j]);
                acc += b * xid;
            }
            c_l.push(acc * s);
            // println!(")");
        }
        // println!();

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

        // println!("usk.id: {}", usk.identity.clone().join("."));
        // println!("ct.id: {}", ct.identity.clone().join("."));

        let m_hat_k = n_k.div_ceil(self.l_c);
        let n_k_prime = min(n_c, self.l_c * m_hat_k);
        // println!("n_k_prime = {}", n_k_prime);
        let diff = n_k_prime - n_k;

        let mut k_prime_1 = usk.k_1;
        if diff > 0 {
            // we need to do ad-hoc delegation
            let mut j = 0;
            for i in n_k..n_k + diff {
                // println!("  extending: {}", ct.identity[i]);
                let xid = hash_to_fr(&ct.identity[i]);
                k_prime_1 += usk.k_2_i[j] * xid;
                j += 1;
            }
        }

        let cap = usk.k_check.len() + 1;
        let mut g1s: Vec<G1> = Vec::with_capacity(cap);
        let mut g2s: Vec<G2> = Vec::with_capacity(cap);

        // println!("k_1*s");
        g1s.push(k_prime_1);
        g2s.push(ct.c_check);

        let mut k = 0;
        for i in 0..usk.k_check.len() {
            // print!("r_{}*(", i);
            let r = usk.k_check[i];

            let num_rel_cs = n_k_prime.div_ceil(self.l_c);
            let num_cs = num_rel_cs.div_ceil(usk.k_check.len());
            let limit = min(n_k_prime, k + num_cs);

            let mut c = G1::zero();
            for j in k..limit {
                if j > 0 {
                    // print!(" + ");
                }
                c += ct.c_l[j];
                // print!("c_{}", j);
            }
            k += num_cs;
            // println!(")");
            g1s.push(-c);
            g2s.push(r);
        }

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
