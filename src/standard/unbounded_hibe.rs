use bit_vec::BitVec;

use crate::blake3::*;
use crate::curve::*;
use crate::field_utils::*;
use crate::standard::unbounded_affine_mac::{
    UnboundedAffineMAC, UnboundedAffineMACSecretKey, UnboundedAffineMACTag,
};

pub struct HIBEPublicKey {
    pub a_g1: Matrix<G1>,
    pub z_g1: Vec<Vec<Matrix<G1>>>,
    pub z_tilde_g1: Vec<Matrix<G1>>,
    pub z_prime_g1: Vec<G1>,
    delegation_key: HIBEDelegationKey,
}

struct HIBEDelegationKey {
    b_g2: Matrix<G2>,
    b_tilde_g2: Matrix<G2>,
    d_g2: Vec<Vec<Matrix<G2>>>,
    e_g2: Vec<Vec<Matrix<G2>>>,
    d_tilde_g2: Vec<Matrix<G2>>,
    e_tilde_g2: Vec<Matrix<G2>>,
}

pub struct HIBESecretKey {
    pub sk_mac: UnboundedAffineMACSecretKey,
    pub y_matrices: Vec<Vec<Matrix<Fr>>>,
    pub y_tilde: Vec<Matrix<Fr>>,
    pub y_prime: Vector<Fr>,
}

pub struct HIBEUserSecretKey {
    pub identity: Vec<String>,
    pub t_g2: Vec<Vec<G2>>,
    pub t_tilde_g2: Vec<Vec<G2>>,
    pub u_g2: Vec<Vec<G2>>,
    pub v_g2: Vec<Vec<G2>>,
    pub u_tilde_g2: Vec<G2>,
    pub v_tilde_g2: Vec<G2>,
}

pub struct HIBECiphertext {
    pub identity: Vec<String>,
    pub c1_g1: Vec<Vec<G1>>,
    pub c2_g1: Vec<Vec<G1>>,
    pub c3_g1: Vec<Vec<G1>>,
    pub c4_g1: Vec<G1>,
}

// Reference: https://eprint.iacr.org/2020/1099.pdf (page 28, figure 14)
pub struct UnboundedHIBE {
    pub k: usize,
    pub gamma: usize,
    pub mac: UnboundedAffineMAC,
}

impl UnboundedHIBE {
    pub fn new(k: usize, gamma: usize) -> Self {
        Self {
            k,
            gamma,
            mac: UnboundedAffineMAC::new(k, gamma),
        }
    }

    fn hash(&self, msgs: &[String]) -> BitVec {
        let mut bytes = Vec::new();
        for m in msgs {
            bytes.extend_from_slice(m.as_bytes());
        }
        blake3_hash_to_bits(&bytes, self.gamma)
    }

    pub fn setup(&self, mut rng: impl Rng) -> (HIBEPublicKey, HIBESecretKey) {
        let sk_mac = self.mac.gen_mac(&mut rng);

        let a_matrix = random_matrix(&mut rng, 2 * self.k, self.k);

        let mut y_matrices = Vec::with_capacity(self.gamma);
        let mut z_g1 = Vec::with_capacity(self.gamma);
        let mut d_g2 = Vec::with_capacity(self.gamma);
        let mut e_g2 = Vec::with_capacity(self.gamma);

        for j in 0..self.gamma {
            let mut y_b = Vec::with_capacity(2);
            let mut z_b = Vec::with_capacity(2);
            let mut d_b = Vec::with_capacity(2);
            let mut e_b = Vec::with_capacity(2);

            for b in 0..2 {
                let y_matrix = random_matrix(&mut rng, self.k, 3 * self.k);

                let x_t = matrix_transpose(&sk_mac.x_matrices[j][b]);
                let y_t = matrix_transpose(&y_matrix);
                let y_x = matrix_concat(&y_t, &x_t);

                let z_matrix = matrix_multiply(&y_x, &a_matrix);
                z_b.push(matrix_lift_g1(&z_matrix));

                let d_matrix = matrix_multiply(&sk_mac.x_matrices[j][b], &sk_mac.b);
                d_b.push(matrix_lift_g2(&d_matrix));

                let e_matrix = matrix_multiply(&y_matrix, &sk_mac.b);
                e_b.push(matrix_lift_g2(&e_matrix));

                y_b.push(y_matrix);
            }

            y_matrices.push(y_b);
            z_g1.push(z_b);
            d_g2.push(d_b);
            e_g2.push(e_b);
        }

        let mut y_tilde: Vec<Matrix<Fr>> = Vec::with_capacity(2);
        let mut z_tilde_g1: Vec<Matrix<G1>> = Vec::with_capacity(2);
        let mut d_tilde_g2: Vec<Matrix<G2>> = Vec::with_capacity(2);
        let mut e_tilde_g2: Vec<Matrix<G2>> = Vec::with_capacity(2);

        for delta in 0..2 {
            let y_tilde_matrix = random_matrix(&mut rng, self.k, 2 * self.k);

            let x_tilde_t = matrix_transpose(&sk_mac.x_tilde[delta]);
            let y_tilde_t = matrix_transpose(&y_tilde_matrix);
            let y_x_tilde = matrix_concat(&y_tilde_t, &x_tilde_t);

            let z_tilde = matrix_multiply(&y_x_tilde, &a_matrix);
            z_tilde_g1.push(matrix_lift_g1(&z_tilde));

            let d_tilde = matrix_multiply(&sk_mac.x_tilde[delta], &sk_mac.b_tilde);
            d_tilde_g2.push(matrix_lift_g2(&d_tilde));

            let e_tilde = matrix_multiply(&y_tilde_matrix, &sk_mac.b_tilde);
            e_tilde_g2.push(matrix_lift_g2(&e_tilde));

            y_tilde.push(y_tilde_matrix);
        }

        let y_prime = random_vector(&mut rng, self.k);
        let y_x_prime = vector_concat(&y_prime, &sk_mac.x_prime);
        let z_prime_field = vector_matrix_mul(&y_x_prime, &a_matrix);
        let z_prime_g1 = vector_lift_g1(&z_prime_field);

        let b_g2 = matrix_lift_g2(&sk_mac.b);
        let b_tilde_g2 = matrix_lift_g2(&sk_mac.b_tilde);
        let a_g1 = matrix_lift_g1(&a_matrix);

        let dk = HIBEDelegationKey {
            b_g2,
            b_tilde_g2,
            d_g2,
            e_g2,
            d_tilde_g2,
            e_tilde_g2,
        };
        let pk = HIBEPublicKey {
            a_g1,
            z_g1,
            z_tilde_g1,
            z_prime_g1,
            delegation_key: dk,
        };

        let sk = HIBESecretKey {
            sk_mac,
            y_matrices,
            y_tilde,
            y_prime,
        };

        (pk, sk)
    }

    pub fn extract(
        &self,
        mut rng: impl Rng,
        sk: &HIBESecretKey,
        identity: Vec<String>,
    ) -> HIBEUserSecretKey {
        let p = identity.len();
        let tag: UnboundedAffineMACTag = self.mac.tag(&mut rng, &sk.sk_mac, identity.clone());

        let t_g2 = tag.t_g2;
        let t_tilde_g2 = tag.t_tilde_g2;
        let u_g2 = tag.u_g2;
        let u_tilde_g2 = tag.u_tilde_g2;
        let t_fields = tag.t_fields;
        let t_tilde_fields = tag.t_tilde_fields;

        let mut v_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut v_tilde = sk.y_prime.clone();

        for i in 0..p {
            let hm_i = self.hash(&identity[0..i + 1]);
            let mut v_i = vector_zero::<Fr>(self.k);
            for (j, b) in hm_i.iter().enumerate() {
                let y_j_b = &sk.y_matrices[j][b as usize];
                let yt = matrix_vector_mul(y_j_b, &t_fields[i]);
                v_i = vector_add(&v_i, &yt);
            }

            let y_tilde1_t = matrix_vector_mul(&sk.y_tilde[0], &t_tilde_fields[i]);
            v_i = vector_add(&v_i, &y_tilde1_t);

            v_g2.push(vector_lift_g2(&v_i));

            let y_tilde2_t = matrix_vector_mul(&sk.y_tilde[1], &t_tilde_fields[i]);
            v_tilde = vector_add(&v_tilde, &y_tilde2_t);
        }

        let v_tilde_g2 = vector_lift_g2(&v_tilde);

        HIBEUserSecretKey {
            identity,
            t_g2,
            t_tilde_g2,
            u_g2,
            v_g2,
            u_tilde_g2,
            v_tilde_g2,
        }
    }

    pub fn delegate(
        &self,
        mut rng: impl Rng,
        mpk: &HIBEPublicKey,
        usk: &HIBEUserSecretKey,
        identity: Vec<String>,
        id_extension: String,
    ) -> HIBEUserSecretKey {
        let p = identity.len();
        assert_eq!(usk.t_g2.len(), p);

        let mut id_prime = identity.clone();
        id_prime.push(id_extension);

        let t_zero = vec![G2::zero(); 3 * self.k];
        let t_tilde_zero = vec![G2::zero(); 2 * self.k];
        let u_zero = vec![G2::zero(); self.k];
        let v_zero = vec![G2::zero(); self.k];

        let mut t_extended = usk.t_g2.clone();
        t_extended.push(t_zero);

        let mut t_tilde_extended = usk.t_tilde_g2.clone();
        t_tilde_extended.push(t_tilde_zero);

        let mut u_extended = usk.u_g2.clone();
        u_extended.push(u_zero);

        let mut v_extended = usk.v_g2.clone();
        v_extended.push(v_zero);

        let usk_extended = HIBEUserSecretKey {
            identity: id_prime.clone(),
            t_g2: t_extended,
            t_tilde_g2: t_tilde_extended,
            u_g2: u_extended,
            v_g2: v_extended,
            u_tilde_g2: usk.u_tilde_g2.clone(),
            v_tilde_g2: usk.v_tilde_g2.clone(),
        };

        self.rerand_usk(&mut rng, mpk, id_prime, &usk_extended)
    }

    pub fn rerand_usk(
        &self,
        mut rng: impl Rng,
        mpk: &HIBEPublicKey,
        identity: Vec<String>,
        usk: &HIBEUserSecretKey,
    ) -> HIBEUserSecretKey {
        let dk = &mpk.delegation_key;
        let p = identity.len();

        let mut t_prime_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut t_tilde_prime_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut u_prime_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut v_prime_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut u_tilde_prime_g2 = usk.u_tilde_g2.clone();
        let mut v_tilde_prime_g2 = usk.v_tilde_g2.clone();

        for i in 0..p {
            let s_prime_i = random_vector(&mut rng, self.k);
            let s_tilde_prime_i = random_vector(&mut rng, self.k);

            let b_s = group2_matrix_vector_mul_msm(&dk.b_g2, &s_prime_i);
            t_prime_g2.push(vector_add_g2(&usk.t_g2[i], &b_s));

            let b_tilde_s = group2_matrix_vector_mul_msm(&dk.b_tilde_g2, &s_tilde_prime_i);
            t_tilde_prime_g2.push(vector_add_g2(&usk.t_tilde_g2[i], &b_tilde_s));

            let hid_i = self.hash(&identity[0..i + 1]);

            let mut u_i_prime = usk.u_g2[i].clone();
            for (j, b) in hid_i.iter().enumerate() {
                let d_s = group2_matrix_vector_mul_msm(&dk.d_g2[j][b as usize], &s_prime_i);
                u_i_prime = vector_add_g2(&u_i_prime, &d_s);
            }
            let d_tilde1_s = group2_matrix_vector_mul_msm(&dk.d_tilde_g2[0], &s_tilde_prime_i);
            u_i_prime = vector_add_g2(&u_i_prime, &d_tilde1_s);
            u_prime_g2.push(u_i_prime);

            let mut v_i_prime = usk.v_g2[i].clone();
            for (j, b) in hid_i.iter().enumerate() {
                let e_s = group2_matrix_vector_mul_msm(&dk.e_g2[j][b as usize], &s_prime_i);
                v_i_prime = vector_add_g2(&v_i_prime, &e_s);
            }
            let e_tilde1_s = group2_matrix_vector_mul_msm(&dk.e_tilde_g2[0], &s_tilde_prime_i);
            v_i_prime = vector_add_g2(&v_i_prime, &e_tilde1_s);
            v_prime_g2.push(v_i_prime);

            let d_tilde2_s = group2_matrix_vector_mul_msm(&dk.d_tilde_g2[1], &s_tilde_prime_i);
            u_tilde_prime_g2 = vector_add_g2(&u_tilde_prime_g2, &d_tilde2_s);

            let e_tilde2_s = group2_matrix_vector_mul_msm(&dk.e_tilde_g2[1], &s_tilde_prime_i);
            v_tilde_prime_g2 = vector_add_g2(&v_tilde_prime_g2, &e_tilde2_s);
        }

        HIBEUserSecretKey {
            identity,
            t_g2: t_prime_g2,
            t_tilde_g2: t_tilde_prime_g2,
            u_g2: u_prime_g2,
            v_g2: v_prime_g2,
            u_tilde_g2: u_tilde_prime_g2,
            v_tilde_g2: v_tilde_prime_g2,
        }
    }

    pub fn encrypt(
        &self,
        mut rng: impl Rng,
        pk: &HIBEPublicKey,
        identity: Vec<String>,
    ) -> (Gt, HIBECiphertext) {
        let p = identity.len();

        let r = random_vector(&mut rng, self.k);
        let c4_g1 = group_matrix_vector_mul_msm(&pk.a_g1, &r);

        let k_g1 = vector_dot_g1(&r, &pk.z_prime_g1);

        let mut c1_g1: Vec<Vec<G1>> = Vec::with_capacity(p);
        let mut c2_g1: Vec<Vec<G1>> = Vec::with_capacity(p);
        let mut c3_g1: Vec<Vec<G1>> = Vec::with_capacity(p);

        for i in 0..p {
            let r_i = random_vector(&mut rng, self.k);

            let c2_g1_i = group_matrix_vector_mul_msm(&pk.a_g1, &r_i);
            c2_g1.push(c2_g1_i);

            let hm_i = self.hash(&identity[0..i + 1]);

            let rows = pk.z_g1[0][0].len();
            let cols = pk.z_g1[0][0][0].len();
            let mut z_i_sum = matrix_zero::<G1>(rows, cols);

            for (j, b) in hm_i.iter().enumerate() {
                let z_j_b = &pk.z_g1[j][b as usize];
                z_i_sum = matrix_add(&z_i_sum, z_j_b);
            }

            let c1_g1_i = group_matrix_vector_mul_msm(&z_i_sum, &r_i);
            c1_g1.push(c1_g1_i);

            let z_tilde1_r_i = group_matrix_vector_mul_msm(&pk.z_tilde_g1[0], &r_i);
            let z_tilde2_r = group_matrix_vector_mul_msm(&pk.z_tilde_g1[1], &r);

            let c3_g1_i = vector_add_g1(&z_tilde1_r_i, &z_tilde2_r);
            c3_g1.push(c3_g1_i);
        }

        let k_t = pairing(k_g1, G2::generator());

        let ct = HIBECiphertext {
            identity,
            c1_g1,
            c2_g1,
            c3_g1,
            c4_g1,
        };

        (k_t, ct)
    }

    pub fn decrypt(&self, usk: &HIBEUserSecretKey, ct: &HIBECiphertext) -> Gt {
        let p = usk.t_g2.len();

        assert_eq!(ct.c1_g1.len(), p);
        assert_eq!(ct.c2_g1.len(), p);
        assert_eq!(ct.c3_g1.len(), p);

        let mut all_pairing = Vec::new();

        for i in 0..p {
            let mut v_u_g2 = usk.v_g2[i].clone();
            v_u_g2.extend_from_slice(&usk.u_g2[i]);

            for l in 0..ct.c2_g1[i].len() {
                all_pairing.push((ct.c2_g1[i][l], v_u_g2[l]));
            }

            for l in 0..ct.c1_g1[i].len() {
                all_pairing.push((-ct.c1_g1[i][l], usk.t_g2[i][l]));
            }

            for l in 0..ct.c3_g1[i].len() {
                all_pairing.push((-ct.c3_g1[i][l], usk.t_tilde_g2[i][l]));
            }
        }

        let mut v_u_tilde_g2 = usk.v_tilde_g2.clone();
        v_u_tilde_g2.extend_from_slice(&usk.u_tilde_g2);

        for l in 0..ct.c4_g1.len() {
            all_pairing.push((ct.c4_g1[l], v_u_tilde_g2[l]));
        }

        multi_pairing_pairs(&all_pairing)
    }
}
