use super::field_utils::*;
use crate::blake3::blake3_hash_to_bits;

use crate::curve::*;

pub struct SecretKey {
    pub b: Matrix<Fr>,
    // x_matrices = [x_{0,0}, x_{0,1}, x_{1,0}, x_{1,1}, ..., x_{l-1,0}, x_{l-1,1}]
    pub x_matrices: Vec<Matrix<Fr>>,
    // x_prime = x'_{0} (only one element because we use l_prime = 0)
    pub x_prime: Vector<Fr>,
}

pub struct Tag {
    pub t_g2: Vec<G2>,
    pub u_g2: Vec<G2>,
    pub t_field: Vector<Fr>,
}

// Reference: https://eprint.iacr.org/2018/834.pdf (page 8, unnumbered figure)
pub struct AffineMAC {
    pub k: usize,
    pub msg_len: usize,
}

impl AffineMAC {
    pub fn new(k: usize, msg_len: usize) -> Self {
        assert_eq!(msg_len % 8, 0);
        Self { k, msg_len }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> SecretKey {
        let b = random_matrix(&mut rng, self.k, self.k);
        let mut x_matrices = Vec::with_capacity(2 * self.msg_len);
        for _ in 0..2 * self.msg_len {
            x_matrices.push(random_matrix(&mut rng, 2 * self.k, self.k));
        }
        let x_prime = random_vector(&mut rng, 2 * self.k);

        SecretKey {
            b,
            x_matrices,
            x_prime,
        }
    }

    pub fn tag(&self, mut rng: impl Rng, sk: &SecretKey, msg: String) -> Tag {
        let msg_bits = blake3_hash_to_bits(msg.as_bytes(), self.msg_len);
        let mut x_m = matrix_zero(2 * self.k, self.k);
        for (i, b) in msg_bits.iter().enumerate() {
            let x_i = &sk.x_matrices[2 * i + b as usize];
            x_m = matrix_add(&x_m, &x_i);
        }

        let s = random_vector(&mut rng, self.k);
        let t_field = matrix_vector_mul(&sk.b, &s);

        let mut u_field = matrix_vector_mul(&x_m, &t_field);
        u_field = vector_add(&u_field, &sk.x_prime);

        let t_g2: Vec<G2> = vector_lift_g2(&t_field);
        let u_g2: Vec<G2> = vector_lift_g2(&u_field);

        Tag {
            t_g2,
            u_g2,
            t_field,
        }
    }

    pub fn verify(&self, sk: &SecretKey, msg: String, tag: &Tag) -> bool {
        assert_eq!(tag.u_g2.len(), 2 * self.k);

        let msg_bits = blake3_hash_to_bits(msg.as_bytes(), self.msg_len);
        let mut x_m = matrix_zero(2 * self.k, self.k);
        for (i, b) in msg_bits.iter().enumerate() {
            let x_i = &sk.x_matrices[2 * i + b as usize];
            x_m = matrix_add(&x_m, &x_i);
        }

        let x_prime = vector_lift_g2(&sk.x_prime);
        let mut expected = matrix_vector_g2_mul_msm(&x_m, &tag.t_g2);
        expected = vector_add_g2(&expected, &x_prime);

        expected.iter().zip(tag.u_g2.iter()).all(|(e, u)| e == u)
    }
}
