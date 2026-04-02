use bit_vec::BitVec;
use ndarray::Array2;
use ndarray::Array3;

use crate::blake3::*;
use crate::field_utils::*;

use crate::curve::*;
use crate::nd_math::*;

pub struct UnboundedAffineMACSecretKey {
    // b[[r, c]]
    //  r: 0..3k (row of matrix)
    //  c: 0..k (columns of matrix)
    pub b: Array2<Fr>,

    // b_tilde[[r, c]]
    //  r: 0..2k (row of matrix)
    //  c: 0..k (columns of matrix)
    pub b_tilde: Array2<Fr>,

    // x_matrices[[j, b, r, c]]
    //  j: 0..gamma
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..3k (column of matrix)
    pub x_matrices: Array4<Fr>,

    // x_tilde[[i, r, c]]
    //  i: 0..2 (x_0 or x_1)
    //  r: 0..k (row of matrix)
    //  c: 0..2k (columns of matrix)
    pub x_tilde: Array3<Fr>,

    pub x_prime: Vector<Fr>,
}

pub struct UnboundedAffineMACTag {
    // t_g2[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..3k (entry in vector)
    pub t_g2: Array2<G2>,

    // t_tilde_g2[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..2k (entry in vector)
    pub t_tilde_g2: Array2<G2>,

    // u_g2[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..k (entry in vector)
    pub u_g2: Array2<G2>,

    pub u_tilde_g2: Vector<G2>,

    // t_fields[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..3k (entry in vector)
    pub t_fields: Array2<Fr>,

    // t_tilde_fields[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..2k (entry in vector)
    pub t_tilde_fields: Array2<Fr>,
}

// Reference: https://eprint.iacr.org/2020/1099.pdf (page 16, figure 4)
pub struct UnboundedAffineMAC {
    pub k: usize,
    pub gamma: usize,
}

impl UnboundedAffineMAC {
    pub fn new(k: usize, gamma: usize) -> Self {
        Self { k, gamma }
    }

    pub fn gen_mac(&self, mut rng: impl Rng) -> UnboundedAffineMACSecretKey {
        let b = Array2::from_shape_simple_fn((3 * self.k, self.k), || Fr::rand(&mut rng));
        let b_tilde = Array2::from_shape_simple_fn((2 * self.k, self.k), || Fr::rand(&mut rng));

        let x_matrices = Array4::from_shape_simple_fn((self.gamma, 2, self.k, 3 * self.k), || {
            Fr::rand(&mut rng)
        });

        let x_tilde = Array3::from_shape_simple_fn((2, self.k, 2 * self.k), || Fr::rand(&mut rng));

        let x_prime = random_vector(&mut rng, self.k);

        UnboundedAffineMACSecretKey {
            b,
            b_tilde,
            x_matrices,
            x_tilde,
            x_prime,
        }
    }

    fn hash(&self, msgs: &[String]) -> BitVec {
        let mut bytes = Vec::new();
        for m in msgs {
            bytes.extend_from_slice(m.as_bytes());
        }
        blake3_hash_to_bits(&bytes, self.gamma)
    }

    pub fn tag(
        &self,
        mut rng: impl Rng,
        sk: &UnboundedAffineMACSecretKey,
        msgs: Vec<String>,
    ) -> UnboundedAffineMACTag {
        let p = msgs.len();
        let mut u_fields = Array2::from_elem((p, self.k), Fr::zero());
        let mut t_fields = Array2::from_elem((p, 3 * self.k), Fr::zero());
        let mut t_tilde_fields = Array2::from_elem((p, 2 * self.k), Fr::zero());

        for i in 0..p {
            let s_i = random_vector(&mut rng, self.k);
            let b = &sk.b.slice(s![.., ..]);
            let t_i = &mut t_fields.slice_mut(s![i, ..]);
            mul_assign_vec_fr(t_i, b, &s_i);
            let t_i = &t_fields.slice(s![i, ..]);

            let s_tilde_i = random_vector(&mut rng, self.k);
            let b_tilde = &sk.b_tilde.slice(s![.., ..]);
            let t_tilde_i = &mut t_tilde_fields.slice_mut(s![i, ..]);
            mul_assign_vec_fr(t_tilde_i, b_tilde, &s_tilde_i);

            let t_tilde_i = &t_tilde_fields.slice(s![i, ..]);

            let h_i = self.hash(&msgs[0..i + 1]);
            let u_i = &mut u_fields.slice_mut(s![i, ..]);
            for (j, b) in h_i.iter().enumerate() {
                let x_j_b = &sk.x_matrices.slice(s![j, b as usize, .., ..]);
                let x_t = mul_vec_view(x_j_b, &t_i);
                add_assign_vec_fr(u_i, &x_t);
            }

            let sk_x_tilde_0 = &sk.x_tilde.slice(s![0, .., ..]);
            let x_tilde = mul_vec_view(&sk_x_tilde_0, &t_tilde_i);
            add_assign_vec_fr(u_i, &x_tilde);
        }

        let (raw_t_fields, offset) = t_fields.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_t_fields);
        let t_g2 = Array2::from_shape_vec((p, 3 * self.k), tmp).unwrap();

        let (raw_t_tilde_fields, offset) = t_tilde_fields.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_t_tilde_fields);
        let t_tilde_g2 = Array2::from_shape_vec((p, 2 * self.k), tmp).unwrap();

        let (raw_u_fields, offset) = u_fields.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_u_fields);
        let u_g2 = Array2::from_shape_vec((p, self.k), tmp).unwrap();

        let mut u_tilde = sk.x_prime.clone();

        let sk_x_tilde_1 = &sk.x_tilde.slice(s![1, .., ..]);
        for i in 0..p {
            let t_tilde_i = &t_tilde_fields.slice(s![i, ..]);
            let tmp = mul_vec_view(&sk_x_tilde_1, &t_tilde_i);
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
        msgs: Vec<String>,
        tag: &UnboundedAffineMACTag,
    ) -> bool {
        let p = msgs.len();

        if tag.t_g2.shape()[0] != p || tag.u_g2.shape()[0] != p {
            return false;
        }

        let h_tilde = random_vector(&mut rng, self.k);

        let mut h_g1 = Vec::with_capacity(p);
        let mut h0_g1 = Vec::with_capacity(p);
        let mut h0_tilde_g1 = Vec::with_capacity(p);

        for i in 0..p {
            let h_i = random_vector(&mut rng, self.k);

            let h_bits = self.hash(&msgs[0..i + 1]);
            let mut h0_i = vector_zero::<Fr>(3 * self.k);
            for (j, b) in h_bits.iter().enumerate() {
                let x_j_b = extract_matrix(&sk.x_matrices.slice(s![j, b as usize, .., ..]));
                let xt_hi = matrix_transpose_vector_mul(&x_j_b, &h_i);
                h0_i = vector_add(&h0_i, &xt_hi);
            }

            let sk_x_tilde_0 = extract_matrix(&sk.x_tilde.slice(s![0, .., ..]));
            let sk_x_tilde_1 = extract_matrix(&sk.x_tilde.slice(s![1, .., ..]));
            let x1_term = matrix_transpose_vector_mul(&sk_x_tilde_0, &h_i);
            let x2_term = matrix_transpose_vector_mul(&sk_x_tilde_1, &h_tilde);

            let h0_tilde_i = vector_add(&x1_term, &x2_term);

            h_g1.push(vector_lift_g1(&h_i));
            h0_g1.push(vector_lift_g1(&h0_i));
            h0_tilde_g1.push(vector_lift_g1(&h0_tilde_i));
        }

        let h_k_scalar = vector_dot_product(&sk.x_prime, &h_tilde);

        let h_tilde_g1 = G1::batch_lift(&h_tilde);

        let cap = p * 6 * self.k;
        let mut g1s = Vec::with_capacity(cap);
        let mut g2s = Vec::with_capacity(cap);

        for i in 0..p {
            // e(h_i, u_i)
            g1s.extend_from_slice(&h_g1[i]);
            for j in 0..self.k {
                g2s.push(tag.u_g2[[i, j]]);
            }

            // -e(h0_i, t_i)
            g1s.extend_from_slice(&h0_g1[i].iter().map(|x| -x).collect::<Vec<_>>());
            for j in 0..3 * self.k {
                g2s.push(tag.t_g2[[i, j]]);
            }

            // -e(h0_tilde_i, t_tilde_i)
            g1s.extend_from_slice(&h0_tilde_g1[i].iter().map(|x| -x).collect::<Vec<_>>());
            for j in 0..2 * self.k {
                g2s.push(tag.t_tilde_g2[[i, j]]);
            }
        }

        // e(h_tilde, u_tilde)
        g1s.extend_from_slice(&h_tilde_g1);
        g2s.extend_from_slice(&tag.u_tilde_g2);

        assert!(!g1s.is_empty());
        assert!(!g2s.is_empty());

        let res = multi_pairing(&g1s, &g2s);
        res == Gt::lift(h_k_scalar)
    }
}
