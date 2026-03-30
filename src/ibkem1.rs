//src/ibkem1.rs
use crate::affine_mac::{AffineMAC, SecretKey as MACSecretKey};
use crate::field_utils::*;
use crate::hashing::*;

use crate::curve::*;

pub struct IBKEM1PublicKey {
    pub m_matrix: Matrix<G1>,
    // z_matrices = [z_{0,0}, z_{0,1}, z_{1,0}, z_{1,1}, ..., z_{l-1,0}, z_{l-1,1}]
    pub z_matrices: Vec<Matrix<G1>>,
    // z_prime = z'_{0} (single vector only because we have l_prime = 0)
    pub z_prime: Vector<G1>,
}

pub struct IBKEM1SecretKey {
    pub mac_sk: MACSecretKey,
    pub y_matrices: Vec<Matrix<Fr>>,
    // y_prime = y'_{0} (single vector only because we have l_prime = 0)
    pub y_prime: Vector<Fr>,
}

pub struct IBKEM1UserSecretKey {
    pub identity: String,
    pub t_g2: Vector<G2>,
    pub u_g2: Vector<G2>,
    pub v_g2: Vector<G2>,
}

pub struct IBKEM1Ciphertext {
    pub identity: String,
    pub c0_g1: Vector<G1>,
    pub c1_g1: Vector<G1>,
}

pub struct IBKEM1 {
    pub k: usize,
    pub msg_len: usize,
    pub mac: AffineMAC,
}

impl IBKEM1 {
    pub fn new(k: usize, msg_len: usize) -> Self {
        Self {
            k,
            msg_len,
            mac: AffineMAC::new(k, msg_len),
        }
    }

    pub fn setup(&self, mut rng: impl Rng) -> (IBKEM1PublicKey, IBKEM1SecretKey) {
        // we fix eta = 2k s.t. matrix formats for (y^T || x^T) * M
        let eta = 2 * self.k;
        let m_matrix = random_matrix(&mut rng, self.k + eta, self.k);
        let mac_sk = self.mac.gen_mac(&mut rng);

        let l = mac_sk.x_matrices.len();

        let mut y_matrices = Vec::with_capacity(l);
        let mut z_matrices = Vec::with_capacity(l);

        for i in 0..l {
            // we use (k x k) instead of (k x n) to ensure format of y_i and x_i matches for concat
            let y_i = random_matrix(&mut rng, self.k, self.k);
            let y_i_transposed = matrix_transpose(&y_i);
            let x_i_transposed = matrix_transpose(&mac_sk.x_matrices[i]);
            let z_i = matrix_concat_multiply(&y_i_transposed, &x_i_transposed, &m_matrix);

            y_matrices.push(y_i);
            z_matrices.push(z_i);
        }

        // specialized to l_prime = 0 based on the MAC we use
        let y_prime = random_vector(&mut rng, self.k);
        let combined = vector_concat(&y_prime, &mac_sk.x_prime);
        let z_prime = matrix_transpose_vector_mul(&m_matrix, &combined);

        let m_g1 = matrix_lift_g1(&m_matrix);

        let z_matrices_g1: Vec<Matrix<G1>> = z_matrices
            .iter()
            .map(|matrix| matrix_lift_g1(&matrix))
            .collect();

        let z_prime_g1 = vector_lift_g1(&z_prime);

        let pk = IBKEM1PublicKey {
            m_matrix: m_g1,
            z_matrices: z_matrices_g1,
            z_prime: z_prime_g1,
        };

        let sk = IBKEM1SecretKey {
            mac_sk,
            y_matrices,
            y_prime,
        };

        (pk, sk)
    }

    pub fn extract(
        &self,
        mut rng: impl Rng,
        sk: &IBKEM1SecretKey,
        identity: String,
    ) -> IBKEM1UserSecretKey {
        let tag = self.mac.tag(&mut rng, &sk.mac_sk, identity.clone());

        let id_bits = blake3_hash_to_bits(identity.as_bytes(), self.msg_len);

        // f_i(m) is specialized to the MAC we use
        let mut v_field = vector_zero::<Fr>(self.k);
        //for i in 0..self.msg_len {
        for (i, b) in id_bits.iter().enumerate() {
            let y_i = &sk.y_matrices[2 * i + b as usize];

            let y_i_t = matrix_vector_mul(&y_i, &tag.t_field);
            v_field = vector_add(&v_field, &y_i_t);
        }

        // Specialized to l_prime = 0 and f'_0(m) = 1 based on the MAC we use
        v_field = vector_add(&v_field, &sk.y_prime);

        let v_g2 = vector_lift_g2(&v_field);

        IBKEM1UserSecretKey {
            identity: identity,
            t_g2: tag.t_g2,
            u_g2: tag.u_g2,
            v_g2,
        }
    }

    pub fn encrypt(
        &self,
        mut rng: impl Rng,
        pk: &IBKEM1PublicKey,
        identity: String,
    ) -> (IBKEM1Ciphertext, Gt) {
        let id_bits = blake3_hash_to_bits(identity.as_bytes(), self.msg_len);
        //let identity = bits.to_bytes();

        let r = random_vector(&mut rng, self.k);
        let c0_g1 = group_matrix_vector_mul_msm(&pk.m_matrix, &r);

        let n = pk.z_matrices[0].len();
        let mut z_i_sum = matrix_zero::<G1>(n, self.k);

        // f_i(m) is specialized to the MAC we use here
        //for i in 0..self.msg_len {
        for (i, b) in id_bits.iter().enumerate() {
            //let b = bit_at(i, &identity);
            let z_i = &pk.z_matrices[2 * i + b as usize];
            z_i_sum = matrix_add(&z_i_sum, &z_i);
        }
        let c1_g1 = group_matrix_vector_mul_msm(&z_i_sum, &r);

        // Specialized to l_prime = 0 and f'_0(m) = 1 based on the MAC we use
        let k_g1 = vector_dot_g1(&r, &pk.z_prime);

        let k_gt = pairing(k_g1, G2::generator());

        let ciphertext = IBKEM1Ciphertext {
            identity,
            c0_g1,
            c1_g1,
        };
        (ciphertext, k_gt)
    }

    pub fn decrypt(&self, usk: &IBKEM1UserSecretKey, ct: &IBKEM1Ciphertext) -> Option<Gt> {
        if &usk.identity != &ct.identity {
            return None;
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
