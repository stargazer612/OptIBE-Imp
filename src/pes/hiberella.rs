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
    pub l_k: usize, // outer partition size
    pub l_c: usize, // inner partition size
}

impl Hiberella {
    pub fn new(l_k: usize, l_c: usize) -> Hiberella {
        assert!(l_k > 0);
        assert!(l_c > 0);
        assert!(l_k % l_c == 0);
        println!("Hiberella(l_k={}, l_c={})\n", l_k, l_c);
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

        println!("usk.id: {}", identity.clone().join("."));

        let m_k = n_k.div_ceil(self.l_k);
        let rs = sample_fr(&mut rng, m_k);

        let mut k_1 = G1::lift(msk.alpha);
        println!("alpha");
        for (i, (l, h)) in chunks(n_k, self.l_k) {
            print!(" + r_{}", i);
            let r = rs[i];
            print!("(");
            let mut sum = G1::zero();
            for j in 0..(h - l).div_ceil(self.l_c) {
                let idx = l / self.l_c + j;
                let b_prime_l = hash_b_prime(idx);
                sum += b_prime_l;
                if j > 0 {
                    print!(" + ");
                }
                print!("b'_{}", l / self.l_c + j);
            }
            for j in l..h {
                let b_i = hash_b(j);
                let xid = hash_to_fr(&identity[j]);

                sum += b_i * xid;

                print!(" + b_{}*x_{}", j, identity[j]);
            }
            k_1 += sum * r;
            println!(")");
        }
        println!("");

        let cap = self.l_k * m_k - n_k;
        let r = rs[m_k - 1];
        let mut k_2_i = Vec::with_capacity(cap);

        for i in n_k..self.l_k * m_k {
            let b_i = hash_b(i);
            k_2_i.push(b_i * r);
            println!("k_(2,{}) = r_{}*b_{}", i, m_k - 1, i);
        }

        let k_check = G2::batch_lift(&rs);

        println!();

        let m_hat_k = n_k.div_ceil(self.l_c);
        let cap = (m_k * self.l_k) / self.l_c - m_hat_k;
        let r = rs[m_k - 1];
        let mut k_3_l = Vec::with_capacity(cap);
        let offset = m_hat_k;
        for i in offset..offset + cap {
            let b_prime_l = hash_b_prime(i);
            k_3_l.push(b_prime_l * r);
            println!("k_(3,{}) = r_{}*b'_{}", i, m_k - 1, i);
        }

        println!();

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

        let m_k = n_k.div_ceil(self.l_k);
        let l_k = self.l_k;
        let l_c = self.l_c;

        let mut new_identity = usk.identity.clone();
        new_identity.push(identity_extension.clone());

        println!("new_identity = {:?}", new_identity);

        let same_primary_bucket = n_k + 1 <= l_k * m_k;
        let same_secondary_bucket = n_k + 1 <= l_c * n_k.div_ceil(l_c);

        if same_primary_bucket {
            let rs = sample_fr(&mut rng, m_k + 1); // TODO: sample one element less in this branch
            let xid = hash_to_fr(&identity_extension);
            let mut new_k_1 = usk.k_1 + usk.k_2_i[0] * xid;
            if !same_secondary_bucket {
                new_k_1 += usk.k_3_l[0];
                println!("same primary bucket but new secondary bucket");
            } else {
                println!("same primary and secondary bucket");
            }
            println!("new_k_1 = k_1 + ...");
            for (i, (l, h)) in chunks(n_k + 1, self.l_k) {
                // let mut b_prime_l: G1 = hash_common_var(2, i).into();
                print!("+ r'_{}*(", i);
                let r = rs[i];
                let mut sum = G1::zero();

                for j in 0..(h - l).div_ceil(self.l_c) {
                    let idx = l / self.l_c + j;
                    let b_prime_l = hash_b_prime(idx);
                    if j > 0 {
                        print!(" + ");
                    }
                    print!("b'_{}", idx);
                    sum += b_prime_l;
                }
                for j in l..h {
                    let xid = hash_to_fr(&new_identity[j]);
                    let b_i = hash_b(j);
                    print!(" + b_{}*x_{}", j, new_identity[j]);
                    sum += b_i * xid;
                }
                new_k_1 += sum * r;
                println!(")");
            }

            // skip the first entry which we used above
            let mut new_k_2_i: Vec<G1> = usk.k_2_i.clone().into_iter().skip(1).collect();
            let mut i = n_k + 1;
            for k in 0..new_k_2_i.len() {
                let b_i = hash_common_var(1, i);
                let r = rs[m_k - 1];
                new_k_2_i[k] += b_i * r;
                println!("k_(2,{}) += r'_{}*b_{}", i, m_k - 1, i);
                i += 1;
            }

            let n = if same_secondary_bucket { 0 } else { 1 };
            let mut new_k_3_l: Vec<G1> = usk.k_3_l.clone().into_iter().skip(n).collect();

            let m_hat_k = n_k.div_ceil(l_c);
            let mut offset = m_hat_k;
            if !same_secondary_bucket {
                offset += 1;
            }
            for k in 0..new_k_3_l.len() {
                let b_prime_l = hash_b_prime(offset);
                let r = rs[m_k - 1];
                new_k_3_l[k] += b_prime_l * r;
                println!("k_(3,{}) += r'_{}*b'_{}", offset, m_k - 1, offset);
                offset += 1;
            }

            let g2 = G2::generator();
            let mut new_k_check = usk.k_check.clone();
            for i in 0..m_k {
                let r = rs[i];
                new_k_check[i] = new_k_check[i] + g2 * r;
            }
            println!();

            USK {
                identity: new_identity.clone(),
                k_1: new_k_1,
                k_2_i: new_k_2_i,
                k_3_l: new_k_3_l,
                k_check: new_k_check,
            }
        } else {
            println!("new primary bucket");
            let rs = sample_fr(&mut rng, m_k + 1);
            let mut new_k_1 = usk.k_1;
            println!("new_k_1 = k_1");
            for (i, (l, h)) in chunks(n_k + 1, self.l_k) {
                // let mut b_prime_l: G1 = hash_common_var(2, i).into();
                let mut sum = G1::zero();

                print!(" + r'_{}*(", i);
                for j in 0..(h - l).div_ceil(self.l_c) {
                    let idx = l / self.l_c + j;
                    let b_prime_l = hash_b_prime(idx);
                    if j > 0 {
                        print!(" + ");
                    }
                    print!("b'_{}", idx);
                    sum += b_prime_l;
                }

                let r = rs[i];
                // TODO: maybe one could use MSM for the loop? A bit tricky, since size is not constant/known?
                for j in l..h {
                    let xid = hash_to_fr(&new_identity[j]);
                    let b_i = hash_common_var(1, j);
                    print!(" + b_{}*x_{}", j, new_identity[j]);
                    sum += b_i * xid;
                }
                new_k_1 += sum * r;
                print!(")");
            }
            println!();

            let cap = self.l_k * (m_k + 1) - (n_k + 2) + 1;
            let mut new_k_2_i = Vec::with_capacity(cap);
            let r = rs[m_k];
            for i in n_k + 1..self.l_k * (m_k + 1) {
                let b_i = hash_common_var(1, i);
                println!("k_(2,{}) += r'_{}*b_{}", i, m_k, i);
                new_k_2_i.push(b_i * r);
            }

            let m_hat_k = (n_k + 1).div_ceil(l_c);
            let cap = l_k * (m_k + 1) / l_c - m_hat_k;
            let mut new_k_3_l = Vec::with_capacity(cap);
            let r = rs[m_k];
            let mut offset = m_hat_k;
            for _ in 0..cap {
                let b_prime_l = hash_b_prime(offset);
                new_k_3_l.push(b_prime_l * r);
                println!("k_(3,{}) += r'_{}*b'_{}", offset, m_k, offset);
                offset += 1;
            }

            let g2 = G2::generator();
            let mut new_k_check = usk.k_check.clone();
            for i in 0..m_k {
                let r = rs[i];
                new_k_check[i] = new_k_check[i] + g2 * r;
            }
            new_k_check.push(g2 * rs[m_k]);

            println!();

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

        println!("ct.id: {}", identity.clone().join("."));

        let m_c = n_c.div_ceil(self.l_c);

        let s = Fr::rand(&mut rng);
        let c_check = G2::lift(s);

        let mut c_l = Vec::with_capacity(m_c);
        for (i, (l, h)) in chunks(n_c, self.l_c) {
            print!("c_{} = s*(", i);
            let mut acc = hash_b_prime(i);
            print!("b'_{}", i);
            for j in l..h {
                let b = hash_b(j);
                print!(" + b_{}*x_{}", j, identity[j]);
                let xid = hash_to_fr(&identity[j]);
                acc += b * xid;
            }
            c_l.push(acc * s);
            println!(")");
        }
        println!();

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

        println!("usk.id: {}", usk.identity.clone().join("."));
        println!("ct.id: {}", ct.identity.clone().join("."));

        let m_hat_k = n_k.div_ceil(self.l_c);
        let n_k_prime = min(n_c, self.l_c * m_hat_k);
        println!("n_k_prime = {}", n_k_prime);
        let diff = n_k_prime - n_k;

        let mut k_prime_1 = usk.k_1;
        if diff > 0 {
            // we need to do ad-hoc delegation
            let mut j = 0;
            for i in n_k..n_k + diff {
                println!("  extending: {}", ct.identity[i]);
                let xid = hash_to_fr(&ct.identity[i]);
                k_prime_1 += usk.k_2_i[j] * xid;
                j += 1;
            }
        }

        let cap = usk.k_check.len() + 1;
        let mut g1s: Vec<G1> = Vec::with_capacity(cap);
        let mut g2s: Vec<G2> = Vec::with_capacity(cap);

        println!("k_1*s");
        g1s.push(k_prime_1);
        g2s.push(ct.c_check);

        // for (i, (l, h)) in chunks(n_k_prime, self.l_k / self.l_c) {
        //     print!("r_{}*(", i);
        //     let r = usk.k_check[i];
        //
        //     let mut c = G1::zero();
        //     for j in l..h {
        //  	if j > l {
        //  	    print!(" + ");
        //  	}
        //  	c += ct.c_l[j];
        //  	print!("c_{}", j);
        //     }
        //
        //     println!(")");
        //     g1s.push(-c);
        //     g2s.push(r);
        // }

        // is this a "chunks" operation?
        // let mut offset = 0;
        // for i in 0..usk.k_check.len() - 1 {
        //     print!("r_{}*(", i);
        //     let r = usk.k_check[i];
        //
        //     let mut c = G1::zero();
        //     for j in offset..offset + self.l_k {
        // 	if j > offset {
        // 	    print!(" + ");
        // 	}
        // 	c += ct.c_l[j];
        // 	print!("c_{}", j);
        //     }
        //     offset += self.l_k;
        //
        //     println!(")");
        //     g1s.push(-c);
        //     g2s.push(r);
        // }
        //
        // let num_processed = (usk.k_check.len() - 1) * self.l_k;
        // println!("num_processed = {}", num_processed);
        // let num_total = n_k_prime;
        // println!("total = {}", num_total);
        // let diff = num_total - num_processed;
        // println!("diff = {}", diff);
        //
        // let r = usk.k_check[usk.k_check.len() - 1];
        // print!("r_{}*(", usk.k_check.len() - 1);
        //
        // let mut c = G1::zero();
        // let limit = offset+diff;
        // for j in offset..limit {
        //     if j > offset {
        // 	print!(" + ");
        //     }
        //     c += ct.c_l[j];
        //     print!("c_{}", j);
        // }
        // println!(")");
        // g1s.push(-c);
        // g2s.push(r);

        //let mut k = 0;
        //let num_rel_cs = n_k_prime.div_ceil(self.l_c);
        //println!("num_rel_cs = {}", num_rel_cs);

        //let num_cs = num_rel_cs.div_ceil(usk.k_check.len());
        //let cs_per_batch = self.l_k / self.l_c;
        //println!("cs_per_batch = {}", cs_per_batch);
        // let num_cs = num_rel_cs self.l_k;
        // println!("num_cs = {}", num_cs);

        let l_k = self.l_k;
        let l_c = self.l_c;
        let n_k_prime = n_k_prime;

        let size_full_key_partition = l_k;
        let num_full_key_partitions = n_k_prime / size_full_key_partition; // floor via integer division
        let size_incomplete_key_partition =
            n_k_prime - num_full_key_partitions * size_full_key_partition;
        let has_incomplete_key_partition = size_incomplete_key_partition != 0;

        let size_full_ct_partition = l_c;
        let num_full_ct_partitions_in_last_key_partition =
            size_incomplete_key_partition / size_full_ct_partition; // floor via integer division
        let size_incomplete_ct_partition = size_incomplete_key_partition
            - num_full_ct_partitions_in_last_key_partition * size_full_ct_partition;
        let has_incomplete_ct_partition = size_incomplete_ct_partition != 0;

        let mut c_offset = 0;
        for i in 0..num_full_key_partitions {
            let r = usk.k_check[i];

            // each full key partition can only contain full ct partitions as well
            // a full key partition is associated with `l_k` IDs
            // a full ct partition is associated with `l_c` IDs
            // => we need `l_k`/`l_c` ct partitions per key partition to match up the IDs
            let batch_size = l_k / l_c;
            let mut c = G1::zero();
            for _ in 0..batch_size {
                c += ct.c_l[c_offset];
                c_offset += 1;
            }

            g1s.push(-c);
            g2s.push(r);
        }

        if has_incomplete_key_partition {
            let r = *usk.k_check.last().unwrap();

            // the last key partition is associated with `size_incomplete_key_partition` IDs
            // they are spread across some full ct partitions
            let mut c = G1::zero();
            for _ in 0..num_full_ct_partitions_in_last_key_partition {
                c += ct.c_l[c_offset];
                c_offset += 1;
            }

            if has_incomplete_ct_partition {
                // and possibly one incomplete ct partition
                c += ct.c_l[c_offset];
            } else {
                // all full ct partitions in last incomplete key partition have been processed already => done!
            }

            g1s.push(-c);
            g2s.push(r);
        } else {
            // all full key partitions have been processed already => done!
        }

        // // iterating through all rs in the usk
        // for i in 0..usk.k_check.len() {
        //
        //     let limit = min(n_k_prime, k + cs_per_batch);
        //     println!("limit = {}", limit);
        //
        //     print!("r_{}*(", i);
        //     let r = usk.k_check[i];
        //
        //     let mut c = G1::zero();
        //     for j in k..limit {
        //         if j > 0 {
        //             print!(" + ");
        //         }
        //         c += ct.c_l[j];
        //         print!("c_{}", j);
        //     }
        //     k += cs_per_batch;
        //     println!(")");
        //     g1s.push(-c);
        //     g2s.push(r);
        // }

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
