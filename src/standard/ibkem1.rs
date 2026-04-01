use ndarray::*;

use crate::blake3::*;
use crate::standard::affine_mac::{AffineMAC, SecretKey as MACSecretKey};
use crate::{IBEScheme, field_utils::*};

use crate::curve::*;

pub struct MPK {
    // m_matrix[[r, c]]
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    m_matrix: Array2<G1>,

    // z_matrices[[i, b, r, c]]
    //  i: 0..msg_len
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    z_matrices: Array4<G1>,

    // z_prime = z'_{0} (single vector only because we have l_prime = 0)
    z_prime: Vector<G1>,
}

pub struct MSK {
    mac_sk: MACSecretKey,

    // y_matrices[[i, b, r, c]]
    //   i: 0..msg_len
    //   b: 0..2 (bit 0 or 1)
    //   r: 0..k (row of matrix)
    //   c: 0..k (column of matrix)
    y_matrices: Array4<Fr>,
    // y_prime = y'_{0} (single vector only because we have l_prime = 0)
    y_prime: Vector<Fr>,
}

pub struct USK {
    pub identity: String,
    t_g2: Vector<G2>,
    u_g2: Vector<G2>,
    v_g2: Vector<G2>,
}

pub struct CT {
    pub identity: String,
    c0_g1: Vector<G1>,
    c1_g1: Vector<G1>,
}

// Reference: https://eprint.iacr.org/2018/834.pdf (page 16, figure 11)
pub struct IBKEM1 {
    k: usize,
    msg_len: usize,
    mac: AffineMAC,
}

impl IBKEM1 {
    pub fn new(k: usize, msg_len: usize) -> Self {
        Self {
            k,
            msg_len,
            mac: AffineMAC::new(k, msg_len),
        }
    }
}

impl IBEScheme for IBKEM1 {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        String::from("ibkem1")
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        // we fix eta = 2k s.t. matrix formats match for (y^T || x^T) * M
        let mac_sk = self.mac.gen_mac(&mut rng);

        let m_matrix = Array2::from_shape_simple_fn((3 * self.k, self.k), || Fr::rand(&mut rng));
        let m = extract(&m_matrix.slice(s![.., ..]));

        let k = self.k;

        let y_matrices =
            Array4::from_shape_simple_fn((self.msg_len, 2, k, k), || Fr::rand(&mut rng));

        let mut z_matrices = Array4::from_elem((self.msg_len, 2, k, k), Fr::zero());

        for i in 0..self.msg_len {
            for b in 0..2 {
                let y_i_transposed = transpose(&y_matrices.slice(s![i, b, .., ..]));

                let j = 2 * i + b as usize;
                let x_i_transposed = matrix_transpose(&mac_sk.x_matrices[j]);

                let z_i = matrix_concat_multiply(&y_i_transposed, &x_i_transposed, &m);

                inject(&mut z_matrices.slice_mut(s![i, b, .., ..]), z_i);
            }
        }

        // specialized to l_prime = 0 based on the MAC we use
        let y_prime = random_vector(&mut rng, k);
        let combined = vector_concat(&y_prime, &mac_sk.x_prime);
        let z_prime = matrix_transpose_vector_mul(&m, &combined);

        let (raw_m, offset) = m_matrix.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_m);
        let m_g1 = Array2::from_shape_vec((3 * k, k), tmp).unwrap();

        let (raw_zs, offset) = z_matrices.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_zs);
        let z_matrices_g1 = Array4::from_shape_vec((self.msg_len, 2, k, k), tmp).unwrap();

        let z_prime_g1 = vector_lift_g1(&z_prime);

        let pk = MPK {
            m_matrix: m_g1,
            z_matrices: z_matrices_g1,
            z_prime: z_prime_g1,
        };

        let sk = MSK {
            mac_sk,
            y_matrices,
            y_prime,
        };

        (sk, pk)
    }

    fn keygen(&self, mut rng: impl Rng, sk: &MSK, identity: String) -> USK {
        let tag = self.mac.tag(&mut rng, &sk.mac_sk, identity.clone());

        let id_bits = blake3_hash_to_bits(identity.as_bytes(), self.msg_len);

        // f_i(m) is specialized to the MAC we use
        let mut v_field = vector_zero::<Fr>(self.k);
        for (i, b) in id_bits.iter().enumerate() {
            let y_i = sk.y_matrices.slice(s![i, b as usize, .., ..]);
            let y_i_t = mul_vec(&y_i, &tag.t_field);
            v_field = vector_add(&v_field, &y_i_t);
        }

        // Specialized to l_prime = 0 and f'_0(m) = 1 based on the MAC we use
        v_field = vector_add(&v_field, &sk.y_prime);

        let v_g2 = vector_lift_g2(&v_field);

        USK {
            identity: identity,
            t_g2: tag.t_g2,
            u_g2: tag.u_g2,
            v_g2,
        }
    }

    fn encrypt(&self, mut rng: impl Rng, pk: &MPK, identity: String) -> (CT, Gt) {
        let id_bits = blake3_hash_to_bits(identity.as_bytes(), self.msg_len);

        let r = random_vector(&mut rng, self.k);
        let m = extract(&pk.m_matrix.slice(s![.., ..]));
        let c0_g1 = group_matrix_vector_mul_msm(&m, &r);

        let n = self.k;
        let mut z_i_sum = matrix_zero::<G1>(n, self.k);

        // f_i(m) is specialized to the MAC we use here
        for (i, b) in id_bits.iter().enumerate() {
            let z_i = extract(&pk.z_matrices.slice(s![i, b as usize, .., ..]));
            z_i_sum = matrix_add(&z_i_sum, &z_i);
        }
        let c1_g1 = group_matrix_vector_mul_msm(&z_i_sum, &r);

        // Specialized to l_prime = 0 and f'_0(m) = 1 based on the MAC we use
        let k_g1 = vector_dot_g1(&r, &pk.z_prime);

        let k_gt = pairing(k_g1, G2::generator());

        let ciphertext = CT {
            identity,
            c0_g1,
            c1_g1,
        };
        (ciphertext, k_gt)
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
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

type MatrixView<'a, T> = ArrayBase<ViewRepr<&'a T>, Dim<[usize; 2]>, T>;

type MutMatrixView<'a, T> = ArrayBase<ViewRepr<&'a mut T>, Dim<[usize; 2]>, T>;

fn extract<T: Zero + Copy>(m: &MatrixView<T>) -> Matrix<T> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    let mut res = matrix_zero(rows, cols);
    for r in 0..rows {
        for c in 0..cols {
            res[r][c] = m[[r, c]];
        }
    }
    res
}

fn inject(m: &mut MutMatrixView<Fr>, src: Matrix<Fr>) {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    for r in 0..rows {
        for c in 0..cols {
            m[[r, c]] = src[r][c];
        }
    }
}

fn transpose(m: &MatrixView<Fr>) -> Vec<Vec<Fr>> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    let mut res = matrix_zero(cols, rows);
    for r in 0..rows {
        for c in 0..cols {
            res[c][r] = m[[r, c]];
        }
    }
    res
}

fn mul_vec(m: &MatrixView<Fr>, v: &Vec<Fr>) -> Vec<Fr> {
    let rows = m.shape()[0];
    let cols = m.shape()[1];
    assert_eq!(cols, v.len());
    let mut res = vec![Fr::zero(); rows];
    for r in 0..rows {
        for c in 0..cols {
            res[r] += m[[r, c]] * v[c];
        }
    }
    res
}
