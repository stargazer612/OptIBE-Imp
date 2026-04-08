use bit_vec::BitVec;
use std::sync::Arc;

use crate::HIBEScheme;
use crate::blake3::blake3_hash_to_bits;
use crate::field_utils::*;
use crate::standard::affine_mac_levels1::{
    AffineMacLevels1, AffineMacLevels1SecretKey, AffineMacLevels1Tag,
};

use crate::curve::*;
use crate::nd_math::*;

pub struct MPK {
    a_g1: Matrix<G1>,
    z_g1: Vec<Vec<Vec<Matrix<G1>>>>,
    z_prime_g1: Vector<G1>,
    delegation_key: Arc<DK>,
}

struct DK {
    b_g2: Matrix<G2>,
    d_g2: Vec<Vec<Vec<Matrix<G2>>>>,
    e_g2: Vec<Vec<Vec<Matrix<G2>>>>,
}

pub struct MSK {
    sk_mac: AffineMacLevels1SecretKey,
    y_matrices: Vec<Vec<Vec<Matrix<Fr>>>>,
    y_prime: Vector<Fr>,
    dk: Arc<DK>,
}

pub struct USK {
    pub identity: Vec<String>,
    t_g2: Vector<G2>,
    u_g2: Vector<G2>,
    v_g2: Vector<G2>,
    delegation_key: UDK,
    mpk_dk: Arc<DK>,
}

struct UDK {
    d_g2: Vec<Vec<Vec<Vector<G2>>>>,
    e_g2: Vec<Vec<Vec<Vector<G2>>>>,
}

pub struct CT {
    pub identity: Vec<String>,
    c0_g1: Vector<G1>,
    c1_g1: Vector<G1>,
}

// Reference: https://eprint.iacr.org/2020/146.pdf (page 89, figure 37)
pub struct HIBKEM1 {
    k: usize,
    max_levels: usize,
    identity_len: usize,
    mac: AffineMacLevels1,
}

impl HIBKEM1 {
    pub fn new(k: usize, max_levels: usize, identity_len: usize) -> Self {
        Self {
            k,
            max_levels,
            identity_len,
            mac: AffineMacLevels1::new(k, max_levels, identity_len),
        }
    }
}

impl HIBEScheme for HIBKEM1 {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        format!(
            "hibkem1(k={}, max_levels={}, id_len={})",
            self.k, self.max_levels, self.identity_len
        )
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let sk_mac = self.mac.gen_mac(&mut rng);

        let a_matrix = random_matrix(&mut rng, 2 * self.k, self.k);

        let mut y_matrices = Vec::with_capacity(self.max_levels);
        let mut z_g1 = Vec::with_capacity(self.max_levels);
        let mut d_g2 = Vec::with_capacity(self.max_levels);
        let mut e_g2 = Vec::with_capacity(self.max_levels);

        for i in 1..=self.max_levels {
            let num_j = i * self.identity_len;
            let mut y_j = Vec::with_capacity(num_j);
            let mut z_j = Vec::with_capacity(num_j);
            let mut d_j = Vec::with_capacity(num_j);
            let mut e_j = Vec::with_capacity(num_j);

            for j in 1..=num_j {
                let mut y_b = Vec::with_capacity(2);
                let mut z_b = Vec::with_capacity(2);
                let mut d_b = Vec::with_capacity(2);
                let mut e_b = Vec::with_capacity(2);

                for b in 0..2 {
                    let y_matrix = random_matrix(&mut rng, self.k, 3 * self.k);
                    y_b.push(y_matrix.clone());

                    let h = self.mac.lin_idx(i, j);
                    let x_mat = extract_matrix(&sk_mac.x_matrices.slice(s![h, b, .., ..]));
                    let x_t = matrix_transpose(&x_mat);
                    let y_t = matrix_transpose(&y_matrix);
                    let y_x = matrix_concat(&y_t, &x_t);

                    let z_matrix = matrix_multiply(&y_x, &a_matrix);
                    z_b.push(matrix_lift_g1(&z_matrix));

                    let b_mat = extract_matrix(&sk_mac.b.slice(s![.., ..]));
                    let d_matrix = matrix_multiply(&x_mat, &b_mat);
                    d_b.push(matrix_lift_g2(&d_matrix));

                    let e_matrix = matrix_multiply(&y_matrix, &b_mat);
                    e_b.push(matrix_lift_g2(&e_matrix));
                }

                y_j.push(y_b);
                z_j.push(z_b);
                d_j.push(d_b);
                e_j.push(e_b);
            }

            y_matrices.push(y_j);
            z_g1.push(z_j);
            d_g2.push(d_j);
            e_g2.push(e_j);
        }

        let y_prime = random_vector(&mut rng, self.k);
        let y_x_prime = vector_concat(&y_prime, &sk_mac.x_prime);

        let z_field = vector_matrix_mul(&y_x_prime, &a_matrix);
        let z_prime_g1 = vector_lift_g1(&z_field);

        let b = extract_matrix(&sk_mac.b.slice(s![.., ..]));
        let b_g2 = matrix_lift_g2(&b);
        let a_g1 = matrix_lift_g1(&a_matrix);

        let dk = Arc::new(DK { b_g2, d_g2, e_g2 });
        let pk = MPK {
            a_g1,
            z_g1,
            z_prime_g1,
            delegation_key: Arc::clone(&dk),
        };
        let sk = MSK {
            sk_mac,
            y_matrices,
            y_prime,
            dk,
        };

        (sk, pk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let p = identity.len();
        assert!(p > 0 && p <= self.max_levels);

        let tag: AffineMacLevels1Tag = self.mac.tag(&mut rng, &msk.sk_mac, identity.clone());
        let t_field = tag.t_field;
        let t_g2 = tag.t_g2;
        let u_g2 = tag.u_g2;

        let mut v = msk.y_prime.clone();

        let mut id_bits = BitVec::with_capacity(p * self.identity_len);
        identity
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.identity_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.identity_len) {
                let b = id_bits[j - 1];
                let y_i_j_b = &msk.y_matrices[i - 1][j - 1][b as usize];
                let y_t = matrix_vector_mul(y_i_j_b, &t_field);
                v = vector_add(&v, &y_t);
            }
        }

        let v_g2 = vector_lift_g2(&v);

        let mut d_g2 = Vec::with_capacity(self.max_levels - p);
        let mut e_g2 = Vec::with_capacity(self.max_levels - p);

        for i in (p + 1)..=self.max_levels {
            let num_j = i * self.identity_len;
            let mut i_d = Vec::with_capacity(num_j);
            let mut i_e = Vec::with_capacity(num_j);

            for j in 1..=num_j {
                let mut j_d = Vec::with_capacity(2);
                let mut j_e = Vec::with_capacity(2);

                for b in 0..=1 {
                    let h = self.mac.lin_idx(i, j);
                    let x_mat = extract_matrix(&msk.sk_mac.x_matrices.slice(s![h, b, .., ..]));
                    let d_field = matrix_vector_mul(&x_mat, &t_field);
                    let d_g2_v = vector_lift_g2(&d_field);
                    j_d.push(d_g2_v);

                    let y_i_j_b = &msk.y_matrices[i - 1][j - 1][b];
                    let e_field = matrix_vector_mul(y_i_j_b, &t_field);
                    let e_g2_v = vector_lift_g2(&e_field);
                    j_e.push(e_g2_v);
                }

                i_d.push(j_d);
                i_e.push(j_e);
            }

            d_g2.push(i_d);
            e_g2.push(i_e);
        }

        let udk = UDK { d_g2, e_g2 };
        let usk = USK {
            identity,
            t_g2,
            u_g2,
            v_g2,
            delegation_key: udk,
            mpk_dk: Arc::clone(&msk.dk),
        };

        usk
    }

    fn delegate(&self, mut rng: impl Rng, mpk: &MPK, usk: &USK, id_extension: String) -> USK {
        let identity = usk.identity.clone();
        let p = identity.len();
        assert!(p > 0 && p < self.max_levels);

        let dk = &mpk.delegation_key;
        let udk = &usk.delegation_key;

        let s_prime = random_vector(&mut rng, self.k);

        let bs_prime = group2_matrix_vector_mul_msm(&dk.b_g2, &s_prime);
        let t_prime_g2 = vector_add_g2(&usk.t_g2, &bs_prime);

        let mut id_prime = identity.clone();
        id_prime.push(id_extension);

        let mut u_prime_g2 = usk.u_g2.clone();

        let mut id_bits = BitVec::with_capacity(p * self.identity_len);
        id_prime
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.identity_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        let num_j = (p + 1) * self.identity_len;
        for j in 1..=num_j {
            let b = id_bits[j - 1];
            let d_vec_g2 = &udk.d_g2[0][j - 1][b as usize];
            u_prime_g2 = vector_add_g2(&u_prime_g2, &d_vec_g2);
        }

        for i in 1..=(p + 1) {
            let num_j = i * self.identity_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let d_cap_g2 = &dk.d_g2[i - 1][j - 1][b as usize];
                let d_cap_s_prime = group2_matrix_vector_mul_msm(&d_cap_g2, &s_prime);
                u_prime_g2 = vector_add_g2(&u_prime_g2, &d_cap_s_prime);
            }
        }

        let mut v_prime_g2 = usk.v_g2.clone();

        let num_j_p1 = (p + 1) * self.identity_len;
        for j in 1..=num_j_p1 {
            let b = id_bits[j - 1];
            let e_vec_g2 = &udk.e_g2[0][j - 1][b as usize];
            v_prime_g2 = vector_add_g2(&v_prime_g2, &e_vec_g2);
        }

        for i in 1..=(p + 1) {
            let num_j = i * self.identity_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let e_cap_g2 = &dk.e_g2[i - 1][j - 1][b as usize];
                let e_cap_s_prime = group2_matrix_vector_mul_msm(&e_cap_g2, &s_prime);
                v_prime_g2 = vector_add_g2(&v_prime_g2, &e_cap_s_prime);
            }
        }

        //udk
        let mut d_prime = Vec::with_capacity(self.max_levels - p);
        let mut e_prime = Vec::with_capacity(self.max_levels - p);

        for i in (p + 2)..=self.max_levels {
            let udk_idx = i - (p + 1);
            let num_j = i * self.identity_len;
            let mut i_d = Vec::with_capacity(num_j);
            let mut i_e = Vec::with_capacity(num_j);

            for j in 1..=num_j {
                let mut j_d = Vec::with_capacity(2);
                let mut j_e = Vec::with_capacity(2);

                for b in 0..=1 {
                    let d_g2 = &udk.d_g2[udk_idx][j - 1][b];

                    let d_cap_g2 = &dk.d_g2[i - 1][j - 1][b];
                    let d_cap_s_prime_g2 = group2_matrix_vector_mul_msm(&d_cap_g2, &s_prime);

                    let d_new_g2 = vector_add_g2(&d_g2, &d_cap_s_prime_g2);
                    j_d.push(d_new_g2);

                    let e_g2 = &udk.e_g2[udk_idx][j - 1][b];

                    let e_cap_g2 = &dk.e_g2[i - 1][j - 1][b as usize];
                    let e_cap_s_prime = group2_matrix_vector_mul_msm(&e_cap_g2, &s_prime);

                    let e_new = vector_add_g2(&e_g2, &e_cap_s_prime);
                    j_e.push(e_new);
                }

                i_d.push(j_d);
                i_e.push(j_e);
            }

            d_prime.push(i_d);
            e_prime.push(i_e);
        }

        let udk_prime = UDK {
            d_g2: d_prime,
            e_g2: e_prime,
        };
        let usk_prime = USK {
            identity: id_prime,
            t_g2: t_prime_g2,
            u_g2: u_prime_g2,
            v_g2: v_prime_g2,
            delegation_key: udk_prime,
            mpk_dk: Arc::clone(&mpk.delegation_key),
        };

        usk_prime
    }

    fn encrypt(&self, mut rng: impl Rng, pk: &MPK, identity: Vec<String>) -> (CT, Gt) {
        let p = identity.len();
        assert!(p > 0 && p <= self.max_levels);

        let r = random_vector(&mut rng, self.k);
        let c0_g1 = group_matrix_vector_mul_msm(&pk.a_g1, &r);

        let n = pk.z_g1[0][0][0].len();
        let mut z_i_sum = matrix_zero::<G1>(n, self.k);

        let mut id_bits = BitVec::with_capacity(p * self.identity_len);
        identity
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.identity_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        for i in 1..=p {
            let num_j = i * self.identity_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let z_i_j = &pk.z_g1[i - 1][j - 1][b as usize];
                z_i_sum = matrix_add(&z_i_sum, &z_i_j);
            }
        }
        let c1_g1 = group_matrix_vector_mul_msm(&z_i_sum, &r);

        let k_g1 = vector_dot_g1(&r, &pk.z_prime_g1);
        let k_t = pairing(k_g1, G2::generator());

        let ct = CT {
            identity,
            c0_g1,
            c1_g1,
        };

        (ct, k_t)
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        if usk.identity.len() < ct.identity.len() {
            let mut rng = rand::thread_rng();

            let tmp_mpk = MPK {
                a_g1: vec![],
                z_g1: vec![],
                z_prime_g1: vec![],
                delegation_key: Arc::clone(&usk.mpk_dk),
            };

            let mut usk_del = self.delegate(
                &mut rng,
                &tmp_mpk,
                usk,
                ct.identity[usk.identity.len()].clone(),
            );

            for depth in (usk.identity.len() + 1)..ct.identity.len() {
                usk_del = self.delegate(&mut rng, &tmp_mpk, &usk_del, ct.identity[depth].clone())
            }
            return self.decrypt(&usk_del, ct);
        }

        let mut w_g2 = usk.v_g2.clone();
        w_g2.extend_from_slice(&usk.u_g2);

        let c0_g1 = &ct.c0_g1;
        let c1_g1 = &ct.c1_g1;

        assert_ne!(c0_g1.len(), 0);
        assert_ne!(c1_g1.len(), 0);
        assert_eq!(c0_g1.len(), w_g2.len());
        assert_eq!(c1_g1.len(), usk.t_g2.len());

        let cap = c0_g1.len() + c1_g1.len();
        let mut g1s = Vec::with_capacity(cap);
        g1s.extend_from_slice(&c0_g1);
        g1s.extend_from_slice(&c1_g1);

        let mut g2s = Vec::with_capacity(cap);
        g2s.extend_from_slice(&w_g2);
        for t in usk.t_g2.iter() {
            g2s.push(-t);
        }

        Some(multi_pairing(&g1s, &g2s))
    }
}

fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let not_longer = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    not_longer && prefix_matches
}
