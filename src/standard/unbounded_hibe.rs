use bit_vec::BitVec;

use crate::HIBEScheme;
use crate::blake3::*;
use crate::field_utils::*;
use crate::standard::unbounded_affine_mac::{
    UnboundedAffineMAC, UnboundedAffineMACSecretKey, UnboundedAffineMACTag,
};

use crate::curve::*;
use crate::nd_math::*;

pub struct MPK {
    // a_g1[[r, c]]
    //  r: 0..2k (row of matrix)
    //  c: 0..k (column of matrix)
    a_g1: Array2<G1>,

    // z_g1[[j, b, r, c]]
    //  j: 0..gamma
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    z_g1: Array4<G1>,

    // z_tilde_g1[[b, r, c]]
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..2k (row of matrix)
    //  c: 0..k (column of matrix)
    z_tilde_g1: Array3<G1>,

    z_prime_g1: Vector<G1>,
    delegation_key: DK,
}

struct DK {
    // b_g2[[r, c]]
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    b_g2: Array2<G2>,

    // b_tilde_g2[[r, c]]
    //  r: 0..2k (row of matrix)
    //  c: 0..k (column of matrix)
    b_tilde_g2: Array2<G2>,

    // d_g2[[j, b, r, c]]
    //  j: 0..gamma
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    d_g2: Array4<G2>,

    // e_g2[[j, b, r, c]]
    //  j: 0..gamma
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    e_g2: Array4<G2>,

    // d_tilde[[b, r, c]]
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    d_tilde_g2: Array3<G2>,

    // e_tilde[[b, r, c]]
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    e_tilde_g2: Array3<G2>,
}

pub struct MSK {
    sk_mac: UnboundedAffineMACSecretKey,

    // y_matrices[[j, b, r, c]]
    //  j: 0..gamma
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..3k (column of matrix)
    y_matrices: Array4<Fr>,

    // y_tilde[[b, r, c]]
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..2k (column of matrix)
    y_tilde: Array3<Fr>,

    y_prime: Vector<Fr>,
}

pub struct USK {
    pub identity: Vec<String>,
    t_g2: Vec<Vec<G2>>,
    t_tilde_g2: Vec<Vec<G2>>,
    u_g2: Vec<Vec<G2>>,
    v_g2: Vec<Vec<G2>>,
    u_tilde_g2: Vec<G2>,
    v_tilde_g2: Vec<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    c1_g1: Vec<Vec<G1>>,
    c2_g1: Vec<Vec<G1>>,
    c3_g1: Vec<Vec<G1>>,
    c4_g1: Vec<G1>,
}

// Reference: https://eprint.iacr.org/2020/1099.pdf (page 28, figure 14)
pub struct UnboundedHIBE {
    k: usize,
    gamma: usize,
    mac: UnboundedAffineMAC,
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
}

impl HIBEScheme for UnboundedHIBE {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        format!("unbounded_hibe(k={}, gamma={})", self.k, self.gamma)
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let sk_mac = self.mac.gen_mac(&mut rng);

        let a_matrix = Array2::from_shape_simple_fn((2 * self.k, self.k), || Fr::rand(&mut rng));
        let y_matrices = Array4::from_shape_simple_fn((self.gamma, 2, self.k, 3 * self.k), || {
            Fr::rand(&mut rng)
        });
        let mut z_matrices = Array4::from_elem((self.gamma, 2, 3 * self.k, self.k), Fr::zero());

        let mut d_matrices = Array4::from_elem((self.gamma, 2, self.k, self.k), Fr::zero());
        let mut e_matrices = Array4::from_elem((self.gamma, 2, self.k, self.k), Fr::zero());

        for j in 0..self.gamma {
            for b in 0..2 {
                let z = &mut z_matrices.slice_mut(s![j, b, .., ..]);
                let y = &y_matrices.slice(s![j, b, .., ..]);
                let x = &sk_mac.x_matrices.slice(s![j, b, .., ..]);
                let a = &a_matrix.slice(s![.., ..]);
                transpose_hcat_mul_assign(z, y, x, a);

                let d = &mut d_matrices.slice_mut(s![j, b, .., ..]);
                let e = &mut e_matrices.slice_mut(s![j, b, .., ..]);
                let b = &sk_mac.b.slice(s![.., ..]);
                mul_assign_mat_fr(d, x, b);
                mul_assign_mat_fr(e, y, b);
            }
        }

        let y_tilde = Array3::from_shape_simple_fn((2, self.k, 2 * self.k), || Fr::rand(&mut rng));
        let mut z_tilde = Array3::from_elem((2, 2 * self.k, self.k), Fr::zero());
        let mut d_tilde = Array3::from_elem((2, self.k, self.k), Fr::zero());
        let mut e_tilde = Array3::from_elem((2, self.k, self.k), Fr::zero());

        for delta in 0..2 {
            let z = &mut z_tilde.slice_mut(s![delta, .., ..]);
            let y_tilde = &y_tilde.slice(s![delta, .., ..]);
            let x_tilde = &sk_mac.x_tilde.slice(s![delta, .., ..]);
            let a = &a_matrix.slice(s![.., ..]);
            transpose_hcat_mul_assign(z, y_tilde, x_tilde, a);

            let d_tilde = &mut d_tilde.slice_mut(s![delta, .., ..]);
            let e_tilde = &mut e_tilde.slice_mut(s![delta, .., ..]);
            let b_tilde = &sk_mac.b_tilde.slice(s![.., ..]);
            mul_assign_mat_fr(d_tilde, x_tilde, b_tilde);
            mul_assign_mat_fr(e_tilde, y_tilde, b_tilde);
        }

        let y_prime = random_vector(&mut rng, self.k);
        let y_x_prime = vector_concat(&y_prime, &sk_mac.x_prime);
        let a_matrix_tmp = extract_matrix(&a_matrix.slice(s![.., ..]));
        let z_prime_field = vector_matrix_mul(&y_x_prime, &a_matrix_tmp);
        let z_prime_g1 = G1::batch_lift(&z_prime_field);

        let (raw_b, offset) = sk_mac.b.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_b);
        let b_g2 = Array2::from_shape_vec((3 * self.k, self.k), tmp).unwrap();

        let (raw_b_tilde, offset) = sk_mac.b_tilde.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_b_tilde);
        let b_tilde_g2 = Array2::from_shape_vec((2 * self.k, self.k), tmp).unwrap();

        let (raw_a_matrix, offset) = a_matrix.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_a_matrix);
        let a_g1 = Array2::from_shape_vec((2 * self.k, self.k), tmp).unwrap();

        let (raw_z_matrix, offset) = z_matrices.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_z_matrix);
        let z_g1 = Array4::from_shape_vec((self.gamma, 2, 3 * self.k, self.k), tmp).unwrap();

        let (raw_z_tilde, offset) = z_tilde.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_z_tilde);
        let z_tilde_g1 = Array3::from_shape_vec((2, 2 * self.k, self.k), tmp).unwrap();

        let (raw_d_matrices, offset) = d_matrices.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_d_matrices);
        let d_g2 = Array4::from_shape_vec((self.gamma, 2, self.k, self.k), tmp).unwrap();

        let (raw_e_matrices, offset) = e_matrices.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_e_matrices);
        let e_g2 = Array4::from_shape_vec((self.gamma, 2, self.k, self.k), tmp).unwrap();

        let (raw_d_tilde, offset) = d_tilde.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_d_tilde);
        let d_tilde_g2 = Array3::from_shape_vec((2, self.k, self.k), tmp).unwrap();

        let (raw_e_tilde, offset) = e_tilde.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_e_tilde);
        let e_tilde_g2 = Array3::from_shape_vec((2, self.k, self.k), tmp).unwrap();

        let dk = DK {
            b_g2,
            b_tilde_g2,
            d_g2,
            e_g2,
            d_tilde_g2,
            e_tilde_g2,
        };
        let pk = MPK {
            a_g1,
            z_g1,
            z_tilde_g1,
            z_prime_g1,
            delegation_key: dk,
        };

        let sk = MSK {
            sk_mac,
            y_matrices,
            y_tilde,
            y_prime,
        };

        (sk, pk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let p = identity.len();
        let tag: UnboundedAffineMACTag = self.mac.tag(&mut rng, &msk.sk_mac, identity.clone());

        let t_g2 = extract_matrix(&tag.t_g2.slice(s![.., ..]));
        let t_tilde_g2 = extract_matrix(&tag.t_tilde_g2.slice(s![.., ..]));
        let u_g2 = extract_matrix(&tag.u_g2.slice(s![.., ..]));
        let u_tilde_g2 = tag.u_tilde_g2;
        let t_fields = tag.t_fields;
        let t_tilde_fields = tag.t_tilde_fields;

        let mut v_g2: Vec<Vec<G2>> = Vec::with_capacity(p);
        let mut v_tilde = msk.y_prime.clone();

        for i in 0..p {
            let hm_i = self.hash(&identity[0..i + 1]);
            let mut v_i = vector_zero::<Fr>(self.k);
            for (j, b) in hm_i.iter().enumerate() {
                let y_j_b = &msk.y_matrices.slice(s![j, b as usize, .., ..]);
                let t_fields_i = &t_fields.slice(s![i, ..]);
                let yt = mul_vec_view(y_j_b, t_fields_i);
                v_i = vector_add(&v_i, &yt);
            }

            let t_tilde_fields_i = extract_vector(&t_tilde_fields.slice(s![i, ..]));
            let y_tilde_0 = extract_matrix(&msk.y_tilde.slice(s![0, .., ..]));
            let y_tilde1_t = matrix_vector_mul(&y_tilde_0, &t_tilde_fields_i);
            v_i = vector_add(&v_i, &y_tilde1_t);

            v_g2.push(vector_lift_g2(&v_i));

            let y_tilde_1 = extract_matrix(&msk.y_tilde.slice(s![1, .., ..]));
            let y_tilde2_t = matrix_vector_mul(&y_tilde_1, &t_tilde_fields_i);
            v_tilde = vector_add(&v_tilde, &y_tilde2_t);
        }

        let v_tilde_g2 = vector_lift_g2(&v_tilde);

        USK {
            identity,
            t_g2,
            t_tilde_g2,
            u_g2,
            v_g2,
            u_tilde_g2,
            v_tilde_g2,
        }
    }

    fn delegate(&self, mut rng: impl Rng, mpk: &MPK, usk: &USK, id_extension: String) -> USK {
        let identity = usk.identity.clone();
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

        let usk_extended = USK {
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

    fn encrypt(&self, mut rng: impl Rng, pk: &MPK, identity: Vec<String>) -> (CT, Gt) {
        let p = identity.len();

        let a = &pk.a_g1.slice(s![.., ..]);
        let r = random_vector(&mut rng, self.k);
        let c4_g1 = mul_mat_g1_vec_msm(&a, &r);

        let k_g1 = vector_dot_g1(&r, &pk.z_prime_g1);

        let mut c1_g1: Vec<Vec<G1>> = Vec::with_capacity(p);
        let mut c2_g1: Vec<Vec<G1>> = Vec::with_capacity(p);
        let mut c3_g1: Vec<Vec<G1>> = Vec::with_capacity(p);

        for i in 0..p {
            let r_i = random_vector(&mut rng, self.k);

            let c2_g1_i = mul_mat_g1_vec_msm(&a, &r_i);
            c2_g1.push(c2_g1_i);

            let hm_i = self.hash(&identity[0..i + 1]);

            let rows = 3 * self.k;
            let cols = self.k;
            let mut z_i_sum = matrix_zero::<G1>(rows, cols);

            for (j, b) in hm_i.iter().enumerate() {
                let z_j_b = extract_matrix(&pk.z_g1.slice(s![j, b as usize, .., ..]));
                z_i_sum = matrix_add(&z_i_sum, &z_j_b);
            }

            let c1_g1_i = group_matrix_vector_mul_msm(&z_i_sum, &r_i);
            c1_g1.push(c1_g1_i);

            let z_tilde_g1_0 = &pk.z_tilde_g1.slice(s![0, .., ..]);
            let z_tilde1_r_i = mul_mat_g1_vec_msm(z_tilde_g1_0, &r_i);
            let z_tilde_g1_1 = &pk.z_tilde_g1.slice(s![1, .., ..]);
            let z_tilde2_r = mul_mat_g1_vec_msm(z_tilde_g1_1, &r);

            let c3_g1_i = vector_add_g1(&z_tilde1_r_i, &z_tilde2_r);
            c3_g1.push(c3_g1_i);
        }

        let k_t = pairing(k_g1, G2::generator());

        let ct = CT {
            identity,
            c1_g1,
            c2_g1,
            c3_g1,
            c4_g1,
        };

        (ct, k_t)
    }

    fn decrypt(&self, usk: &USK, ct: &CT) -> Option<Gt> {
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

        Some(multi_pairing_pairs(&all_pairing))
    }
}

impl UnboundedHIBE {
    pub fn rerand_usk(
        &self,
        mut rng: impl Rng,
        mpk: &MPK,
        identity: Vec<String>,
        usk: &USK,
    ) -> USK {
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

            let b_s = mul_mat_g2_vec_msm(&dk.b_g2.slice(s![.., ..]), &s_prime_i);
            t_prime_g2.push(vector_add_g2(&usk.t_g2[i], &b_s));

            let b_tilde_s = mul_mat_g2_vec_msm(&dk.b_tilde_g2.slice(s![.., ..]), &s_tilde_prime_i);
            t_tilde_prime_g2.push(vector_add_g2(&usk.t_tilde_g2[i], &b_tilde_s));

            let hid_i = self.hash(&identity[0..i + 1]);

            let mut u_i_prime = usk.u_g2[i].clone();
            for (j, b) in hid_i.iter().enumerate() {
                let d_s = mul_mat_g2_vec_msm(&dk.d_g2.slice(s![j, b as usize, .., ..]), &s_prime_i);
                u_i_prime = vector_add_g2(&u_i_prime, &d_s);
            }
            let d_tilde1_s =
                mul_mat_g2_vec_msm(&dk.d_tilde_g2.slice(s![0, .., ..]), &s_tilde_prime_i);
            //let d_tilde1_s = group2_matrix_vector_mul_msm(&dk.d_tilde_g2[0], &s_tilde_prime_i);
            u_i_prime = vector_add_g2(&u_i_prime, &d_tilde1_s);
            u_prime_g2.push(u_i_prime);

            let mut v_i_prime = usk.v_g2[i].clone();
            for (j, b) in hid_i.iter().enumerate() {
                let e_s = mul_mat_g2_vec_msm(&dk.e_g2.slice(s![j, b as usize, .., ..]), &s_prime_i);
                v_i_prime = vector_add_g2(&v_i_prime, &e_s);
            }
            let e_tilde1_s =
                mul_mat_g2_vec_msm(&dk.e_tilde_g2.slice(s![0, .., ..]), &s_tilde_prime_i);
            //let e_tilde1_s = group2_matrix_vector_mul_msm(&dk.e_tilde_g2[0], &s_tilde_prime_i);
            v_i_prime = vector_add_g2(&v_i_prime, &e_tilde1_s);
            v_prime_g2.push(v_i_prime);

            let d_tilde2_s =
                mul_mat_g2_vec_msm(&dk.d_tilde_g2.slice(s![1, .., ..]), &s_tilde_prime_i);
            //let d_tilde2_s = group2_matrix_vector_mul_msm(&dk.d_tilde_g2[1], &s_tilde_prime_i);
            u_tilde_prime_g2 = vector_add_g2(&u_tilde_prime_g2, &d_tilde2_s);

            let e_tilde2_s =
                mul_mat_g2_vec_msm(&dk.e_tilde_g2.slice(s![1, .., ..]), &s_tilde_prime_i);
            //let e_tilde2_s = group2_matrix_vector_mul_msm(&dk.e_tilde_g2[1], &s_tilde_prime_i);
            v_tilde_prime_g2 = vector_add_g2(&v_tilde_prime_g2, &e_tilde2_s);
        }

        USK {
            identity,
            t_g2: t_prime_g2,
            t_tilde_g2: t_tilde_prime_g2,
            u_g2: u_prime_g2,
            v_g2: v_prime_g2,
            u_tilde_g2: u_tilde_prime_g2,
            v_tilde_g2: v_tilde_prime_g2,
        }
    }
}
