use crate::bit_utils::bit_at;
use crate::curve::*;
use crate::field_utils::*;
use crate::hashing::*;

pub struct UnboundedAffineMACSecretKey {
    pub b: Matrix<Fr>,
    pub b_tilde: Matrix<Fr>,
    pub x_matrices: Vec<Vec<Matrix<Fr>>>,
    pub x_tilde: Vec<Matrix<Fr>>,
    pub x_prime: Vector<Fr>,
}

pub struct UnboundedAffineMACTag {
    pub t_g2: Vec<Vec<G2>>,
    pub t_tilde_g2: Vec<Vec<G2>>,
    pub u_g2: Vec<Vec<G2>>,
    pub u_tilde_g2: Vec<G2>,
    pub t_fields: Vec<Vector<Fr>>,
    pub t_tilde_fields: Vec<Vector<Fr>>,
}

// Reference: https://eprint.iacr.org/2020/1099.pdf (page 28, figure 4)
pub struct UnboundedAffineMAC {
    pub k: usize,
    pub gamma: usize,
}

impl UnboundedAffineMAC {
    pub fn new(k: usize, gamma: usize) -> Self {
        Self { k, gamma }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> UnboundedAffineMACSecretKey {
        let b = random_matrix(&mut rng, 3 * self.k, self.k);
        let b_tilde = random_matrix(&mut rng, 2 * self.k, self.k);

        let mut x_matrices = Vec::with_capacity(self.gamma);
        for _ in 0..self.gamma {
            let mut x_matrix = Vec::with_capacity(2);
            for _ in 0..2 {
                x_matrix.push(random_matrix(&mut rng, self.k, 3 * self.k));
            }
            x_matrices.push(x_matrix);
        }

        let x_tilde1 = random_matrix(&mut rng, self.k, 2 * self.k);
        let x_tilde2 = random_matrix(&mut rng, self.k, 2 * self.k);
        let mut x_tilde = Vec::with_capacity(2);
        x_tilde.push(x_tilde1);
        x_tilde.push(x_tilde2);

        let x_prime = random_vector(&mut rng, self.k);

        UnboundedAffineMACSecretKey {
            b,
            b_tilde,
            x_matrices,
            x_tilde,
            x_prime,
        }
    }

    fn hash_prefix(&self, m: &[Vec<u8>], i: usize) -> Vec<u8> {
        let mut prefix = Vec::new();

        for j in 0..i {
            prefix.extend_from_slice(&m[j]);
        }

        blake3_hash_to_bits(&prefix, self.gamma).to_bytes()
    }

    pub fn tag(
        &self,
        mut rng: impl Rng,
        sk: &UnboundedAffineMACSecretKey,
        m: &[Vec<u8>],
    ) -> UnboundedAffineMACTag {
        let p = m.len();

        let mut t_g2 = Vec::with_capacity(p);
        let mut t_tilde_g2 = Vec::with_capacity(p);
        let mut u_g2 = Vec::with_capacity(p);

        let mut t_fields: Vec<Vector<Fr>> = Vec::with_capacity(p);
        let mut t_tilde_fields: Vec<Vector<Fr>> = Vec::with_capacity(p);

        for i in 0..p {
            let s_i = random_vector(&mut rng, self.k);
            let t_i = matrix_vector_mul(&sk.b, &s_i);
            t_fields.push(t_i.clone());

            let s_tilde_i = random_vector(&mut rng, self.k);
            let t_tilde_i = matrix_vector_mul(&sk.b_tilde, &s_tilde_i);

            t_tilde_fields.push(t_tilde_i.clone());

            let h_i = self.hash_prefix(m, i + 1);

            let mut u_i = vector_zero::<Fr>(self.k);

            for j in 0..self.gamma {
                let b = bit_at(j, &h_i);
                let x_j_b = &sk.x_matrices[j][b];

                let x_t = matrix_vector_mul(x_j_b, &t_i);
                u_i = vector_add(&u_i, &x_t);
            }

            let x_tilde = matrix_vector_mul(&sk.x_tilde[0], &t_tilde_i);
            u_i = vector_add(&u_i, &x_tilde);

            t_g2.push(vector_lift_g2(&t_i));
            t_tilde_g2.push(vector_lift_g2(&t_tilde_i));
            u_g2.push(vector_lift_g2(&u_i));
        }

        let mut u_tilde = sk.x_prime.clone();

        for i in 0..p {
            let tmp = matrix_vector_mul(&sk.x_tilde[1], &t_tilde_fields[i]);
            u_tilde = vector_add(&u_tilde, &tmp);
        }

        let u_tilde_g2 = vector_lift_g2(&u_tilde);

        UnboundedAffineMACTag {
            t_g2,
            t_tilde_g2,
            u_g2,
            u_tilde_g2,
            t_fields,
            t_tilde_fields,
        }
    }

    pub fn verify(
        &self,
        mut rng: impl Rng,
        sk: &UnboundedAffineMACSecretKey,
        m: &[Vec<u8>],
        tag: &UnboundedAffineMACTag,
    ) -> bool {
        let p = m.len();

        if tag.t_g2.len() != p || tag.u_g2.len() != p {
            return false;
        }

        let h_tilde = random_vector(&mut rng, self.k);

        let mut h_g1 = Vec::with_capacity(p);
        let mut h0_g1 = Vec::with_capacity(p);
        let mut h0_tilde_g1 = Vec::with_capacity(p);

        for i in 0..p {
            let h_i = random_vector(&mut rng, self.k);

            let h_bits = self.hash_prefix(m, i + 1);

            let mut h0_i = vector_zero::<Fr>(3 * self.k);

            for j in 0..self.gamma {
                let bit = bit_at(j, &h_bits);
                let x_j_b = &sk.x_matrices[j][bit];

                let xt_hi = matrix_transpose_vector_mul(x_j_b, &h_i);
                h0_i = vector_add(&h0_i, &xt_hi);
            }

            let x1_term = matrix_transpose_vector_mul(&sk.x_tilde[0], &h_i);
            let x2_term = matrix_transpose_vector_mul(&sk.x_tilde[1], &h_tilde);

            let h0_tilde_i = vector_add(&x1_term, &x2_term);

            h_g1.push(vector_lift_g1(&h_i));
            h0_g1.push(vector_lift_g1(&h0_i));
            h0_tilde_g1.push(vector_lift_g1(&h0_tilde_i));
        }

        let h_k_scalar = vector_dot_product(&sk.x_prime, &h_tilde);
        let h_k_g1 = G1::lift(h_k_scalar);

        let h_tilde_g1 = vector_lift_g1(&h_tilde);

        let mut all_pairing = Vec::new();

        for i in 0..p {
            // e(h_i, u_i)
            for (j, &h_elem) in h_g1[i].iter().enumerate() {
                all_pairing.push((h_elem, tag.u_g2[i][j]));
            }

            // -e(h0_i, t_i)
            for (j, &h0_elem) in h0_g1[i].iter().enumerate() {
                all_pairing.push((-h0_elem, tag.t_g2[i][j]));
            }

            // -e(h0_tilde_i, t_tilde_i)
            for (j, &h0_tilde_elem) in h0_tilde_g1[i].iter().enumerate() {
                all_pairing.push((-h0_tilde_elem, tag.t_tilde_g2[i][j]));
            }
        }

        // e(h_tilde, u_tilde)
        for (j, &h_tilde_elem) in h_tilde_g1.iter().enumerate() {
            all_pairing.push((h_tilde_elem, tag.u_tilde_g2[j]));
        }

        all_pairing.push((-h_k_g1, G2::generator()));

        assert!(!all_pairing.is_empty());
        multi_pairing_pairs(&all_pairing) == Gt::one()
    }
}
