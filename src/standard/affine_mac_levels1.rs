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

    // x_matrices[[h, b, r, c]]
    //  h: 0..max_levels*(max_levels+1)*id_len/2 (see `lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..3k (column of matrix)
    pub x_matrices: Array4<Fr>,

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
    pub id_len: usize,
}

impl AffineMacLevels1 {
    // In the paper each matrix `x` is indexed by [i, j, b]. The indices for `i` and `j`, however,
    // do not span a "rectangular" matrix, but rather a pyramid. For example, i = {1, 2, 3} and
    // j = {1, 2, 3, 4} gives
    // i=1: x_{1,1}, x_{1,2}, x_{1,3}, x_{1,4}
    // i=2: x_{2,1}, x_{2,2}, x_{2,3}, x_{2,4},
    //      x_{2,5}, x_{2,6}, x_{2,7}, x_{2,8}
    // i=3: x_{3,1}, x_{3,2}, x_{3,3}, x_{3,4},
    //      x_{3,5}, x_{3,6}, x_{3,7}, x_{3,8},
    //      x_{3,9}, x_{3,A}, x_{3,B}, x_{3,C}.
    // To represent this using `ndarray` we use an auxiliary index `h` into a linear collection.
    // Using Gauss, we have a total of |J|*|I|*(|I|+1)/2 elements.
    // Further,
    // - for a given `i` we need to "skip" i*(i-1)/2 full slices of the pyramid (each of size |J|).
    // - for a given `j` we need to "skip" j-1 elements
    // - we subtract 1 for zero-based indexing.
    // Note that we assume `i` and `j` to be 1-based indices.
    pub fn lin_idx(&self, i: usize, j: usize) -> usize {
        i * (i - 1) * self.id_len / 2 + j - 1
    }
}

impl AffineMacLevels1 {
    pub fn new(k: usize, max_levels: usize, id_len: usize) -> Self {
        assert!(k > 0, "k must be positive");
        assert!(max_levels > 0, "max_levels must be positive");
        assert!(id_len <= 256, "Blake3 only supports 256-bit outputs");
        Self {
            k,
            max_levels,
            id_len,
        }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> AffineMacLevels1SecretKey {
        let b = Array2::from_shape_simple_fn((3 * self.k, self.k), || Fr::rand(&mut rng));
        let max_h = self.max_levels * (self.max_levels + 1) * self.id_len / 2;
        let x_matrices =
            Array4::from_shape_simple_fn((max_h, 2, self.k, 3 * self.k), || Fr::rand(&mut rng));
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

        let mut msgs_bits = BitVec::with_capacity(p * self.id_len);
        msgs.iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| msgs_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.id_len) {
                let b = msgs_bits[j - 1];
                let h = self.lin_idx(i, j);
                let x_m = &sk_mac.x_matrices.slice(s![h, b as usize, .., ..]);
                let x_t = mul_vec(x_m, &t_field);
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

        let mut msgs_bits = BitVec::with_capacity(p * self.id_len);
        msgs.iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| msgs_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.id_len) {
                let b = msgs_bits[j - 1];
                let h = self.lin_idx(i, j);
                let x_m = &sk_mac.x_matrices.slice(s![h, b as usize, .., ..]);
                let x_t = mul_vec(x_m, &tag.t_field);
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
