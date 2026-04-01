use crate::blake3::blake3_hash_to_bits;
use crate::field_utils::*;

use crate::curve::*;
use crate::nd_math::*;

pub struct SecretKey {
    // b_matrix[[r, c]]
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    b: Array2<Fr>,

    // x_matrices[[i, b, r, c]]
    //  i: 0..msg_len
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..2k (row of matrix)
    //  c: 0..k (column of matrix)
    pub x_matrices: Array4<Fr>,

    // x_prime = x'_{0} (only one element because we use l_prime = 0)
    pub x_prime: Vector<Fr>,
}

pub struct Tag {
    pub t_g2: Vector<G2>,
    pub u_g2: Vector<G2>,
    pub t_field: Vector<Fr>,
}

// Reference: https://eprint.iacr.org/2018/834.pdf (page 8, unnumbered figure)
pub struct AffineMAC {
    pub k: usize,
    pub msg_len: usize,
}

impl AffineMAC {
    pub fn new(k: usize, msg_len: usize) -> Self {
        assert!(msg_len <= 256, "Blake3 only supports 256-bit outputs");
        Self { k, msg_len }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> SecretKey {
        let k = self.k;

        let b = Array2::from_shape_simple_fn((k, k), || Fr::rand(&mut rng));
        let x_matrices =
            Array4::from_shape_simple_fn((self.msg_len, 2, 2 * k, k), || Fr::rand(&mut rng));
        let x_prime = random_vector(&mut rng, 2 * k);

        SecretKey {
            b,
            x_matrices,
            x_prime,
        }
    }

    pub fn tag(&self, mut rng: impl Rng, sk: &SecretKey, msg: String) -> Tag {
        let k = self.k;
        let msg_bits = blake3_hash_to_bits(msg.as_bytes(), self.msg_len);

        let mut x_m = Array2::from_elem((2 * k, k), Fr::zero());
        for (i, b) in msg_bits.iter().enumerate() {
            let x_i = &sk.x_matrices.slice(s![i, b as usize, .., ..]);
            let x_m = &mut x_m.slice_mut(s![.., ..]);
            add_assign(x_m, x_i);
        }

        let s = random_vector(&mut rng, self.k);
        let b = sk.b.slice(s![.., ..]);
        let t_field = mul_vec(&b, &s);

        let x_m = &x_m.slice(s![.., ..]);
        let mut u_field = mul_vec(&x_m, &t_field);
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
        let k = self.k;
        assert_eq!(tag.u_g2.len(), 2 * k);
        let msg_bits = blake3_hash_to_bits(msg.as_bytes(), self.msg_len);

        let mut x_m = Array2::from_elem((2 * k, k), Fr::zero());
        for (i, b) in msg_bits.iter().enumerate() {
            let x_i = &sk.x_matrices.slice(s![i, b as usize, .., ..]);
            let x_m = &mut x_m.slice_mut(s![.., ..]);
            add_assign(x_m, x_i);
        }

        let x_m = x_m.slice(s![.., ..]);
        let x_prime = vector_lift_g2(&sk.x_prime);
        let mut expected = mul_mat_vec_g2_msm(&x_m, &tag.t_g2);
        expected = vector_add_g2(&expected, &x_prime);

        expected.iter().zip(tag.u_g2.iter()).all(|(e, u)| e == u)
    }
}
