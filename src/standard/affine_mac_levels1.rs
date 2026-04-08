use bit_vec::BitVec;

use crate::blake3::blake3_hash_to_bits;
use crate::field_utils::*;

use crate::curve::*;
use crate::nd_math::*;

pub struct AffineMacLevels1SecretKey {
    // b[[r, c]]
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    pub b: Array2<Fr>,
    pub x_matrices: Vec<Vec<Vec<Matrix<Fr>>>>,
    pub x_prime: Vector<Fr>,
}

pub struct AffineMacLevels1Tag {
    pub t_g2: Vector<G2>,
    pub u_g2: Vector<G2>,
    pub t_field: Vector<Fr>,
}

// Reference: https://eprint.iacr.org/2020/146.pdf (page 26, figure 9)
pub struct AffineMacLevels1 {
    pub k: usize,
    pub max_levels: usize,
    pub identity_len: usize,
}

impl AffineMacLevels1 {
    pub fn new(k: usize, max_levels: usize, identity_len: usize) -> Self {
        assert!(k > 0, "k must be positive");
        assert!(max_levels > 0, "max_levels must be positive");
        assert!(identity_len <= 256, "Blake3 only supports 256-bit outputs");
        Self {
            k,
            max_levels,
            identity_len,
        }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> AffineMacLevels1SecretKey {
        let b = Array2::from_shape_simple_fn((3 * self.k, self.k), || Fr::rand(&mut rng));
        let mut x_matrices = Vec::with_capacity(self.max_levels);
        for i in 1..=self.max_levels {
            let num_j = i * self.identity_len;
            let mut i_matrices = Vec::with_capacity(num_j);
            for _j in 0..num_j {
                let mut b_matrices = Vec::with_capacity(2);
                for _b in 0..2 {
                    let x_matrix = random_matrix(&mut rng, self.k, 3 * self.k);
                    b_matrices.push(x_matrix);
                }

                i_matrices.push(b_matrices);
            }

            x_matrices.push(i_matrices);
        }

        let x_prime = random_vector(&mut rng, self.k);

        AffineMacLevels1SecretKey {
            b,
            x_matrices,
            x_prime,
        }
    }

    pub fn tag(
        &self,
        mut rng: impl Rng,
        sk_mac: &AffineMacLevels1SecretKey,
        msgs: Vec<String>,
    ) -> AffineMacLevels1Tag {
        let p = msgs.len();
        assert!(p > 0 && p <= self.max_levels, "Invalid depth p");

        let s = random_vector(&mut rng, self.k);
        let t_field = mul_vec(&sk_mac.b.slice(s![.., ..]), &s);
        let t_g2 = vector_lift_g2(&t_field);

        let mut u = sk_mac.x_prime.clone();

        let mut msgs_bits = BitVec::with_capacity(p * self.identity_len);
        msgs.iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.identity_len))
            .for_each(|mut bv| msgs_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.identity_len) {
                let b = msgs_bits[j - 1];
                let x_i_j_b = &sk_mac.x_matrices[i - 1][j - 1][b as usize];
                let x_t = matrix_vector_mul(x_i_j_b, &t_field);
                u = vector_add(&u, &x_t);
            }
        }

        let u_g2 = vector_lift_g2(&u);

        AffineMacLevels1Tag {
            t_g2,
            u_g2,
            t_field,
        }
    }

    pub fn verify(
        &self,
        sk_mac: &AffineMacLevels1SecretKey,
        msgs: Vec<String>,
        tag: &AffineMacLevels1Tag,
    ) -> bool {
        let p = msgs.len();

        if p == 0 || p > self.max_levels {
            return false;
        }

        if tag.t_g2.len() != 3 * self.k {
            return false;
        }

        if tag.u_g2.len() != self.k {
            return false;
        }

        let mut u_expected = sk_mac.x_prime.clone();

        let mut msgs_bits = BitVec::with_capacity(p * self.identity_len);
        msgs.iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.identity_len))
            .for_each(|mut bv| msgs_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.identity_len) {
                let b = msgs_bits[j - 1];
                let x_i_j_b = &sk_mac.x_matrices[i - 1][j - 1][b as usize];
                let x_t = matrix_vector_mul(x_i_j_b, &tag.t_field);
                u_expected = vector_add(&u_expected, &x_t);
            }
        }

        let u_expected_g2 = vector_lift_g2(&u_expected);

        u_expected_g2
            .iter()
            .zip(tag.u_g2.iter())
            .all(|(e, u)| e == u)
    }
}
