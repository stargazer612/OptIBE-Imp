use bit_vec::BitVec;

use crate::HIBEScheme;
use crate::blake3::*;
use crate::field_utils::*;
use crate::standard::unbounded_affine_mac::{UnboundedAffineMAC, UnboundedAffineMACSecretKey};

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

    // t_g2[[j, n]]
    //  j: 0..p (current hierarchy level)
    //  n: 0..3k (entry in vector)
    t_g2: Array2<G2>,

    // t_tilde_g2[[j, n]]
    //  j: 0..p (current hierarchy level)
    //  n: 0..2k (entry in vector)
    t_tilde_g2: Array2<G2>,

    // u_g2[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..k (entry in vector)
    u_g2: Array2<G2>,

    // v_g2[[i, n]]
    //  i: 0..p (current hierarchy level)
    //  n: 0..k (entry in vector)
    v_g2: Array2<G2>,

    u_tilde_g2: Vector<G2>,
    v_tilde_g2: Vector<G2>,
}

pub struct CT {
    pub identity: Vec<String>,

    // c1_g1[[j, n]]
    //  j: 0..p (current hierarchy level)
    //  n: 0..3k (entry in vector)
    c1_g1: Array2<G1>,

    // c2_g1[[j, n]]
    //  j: 0..p (current hierarchy level)
    //  n: 0..2k (entry in vector)
    c2_g1: Array2<G1>,

    // c3_g1[[j, n]]
    //  j: 0..p (current hierarchy level)
    //  n: 0..2k (entry in vector)
    c3_g1: Array2<G1>,

    c4_g1: Vector<G1>,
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
        let z_prime_field =
            transpose_hcat_vec_mul(&y_prime, &sk_mac.x_prime, &a_matrix.slice(s![.., ..]));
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
        let tag = self.mac.tag(&mut rng, &msk.sk_mac, identity.clone());

        let t_g2 = tag.t_g2;
        let t_tilde_g2 = tag.t_tilde_g2;
        let u_g2 = tag.u_g2;
        let u_tilde_g2 = tag.u_tilde_g2;
        let t_fields = tag.t_fields;
        let t_tilde_fields = tag.t_tilde_fields;

        let mut v = Array2::from_elem((p, self.k), Fr::zero());
        let mut v_tilde = msk.y_prime.clone();

        for i in 0..p {
            let hm_i = self.hash(&identity[0..i + 1]);
            let v = &mut v.slice_mut(s![i, ..]);
            for (j, b) in hm_i.iter().enumerate() {
                let y_j_b = &msk.y_matrices.slice(s![j, b as usize, .., ..]);
                let t_fields_i = &t_fields.slice(s![i, ..]);
                let yt = mul_vec_view(y_j_b, t_fields_i);
                add_assign_vec_fr(v, &yt);
            }

            let t_tilde_fields_i = &t_tilde_fields.slice(s![i, ..]);
            let y_tilde_0 = &msk.y_tilde.slice(s![0, .., ..]);
            let y_tilde1_t = mul_vec_view(&y_tilde_0, t_tilde_fields_i);
            add_assign_vec_fr(v, &y_tilde1_t);

            let y_tilde_1 = &msk.y_tilde.slice(s![1, .., ..]);
            let y_tilde2_t = mul_vec_view(&y_tilde_1, &t_tilde_fields_i);
            v_tilde = vector_add(&v_tilde, &y_tilde2_t);
        }

        let (raw_v, offset) = v.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_v);
        let v_g2 = Array2::from_shape_vec((p, self.k), tmp).unwrap();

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
        assert_eq!(usk.t_g2.shape()[0], p);

        let mut id_prime = identity.clone();
        id_prime.push(id_extension);

        let t_zero = Array1::from_elem(3 * self.k, G2::zero());
        let t_tilde_zero = Array1::from_elem(2 * self.k, G2::zero());
        let u_zero = Array1::from_elem(self.k, G2::zero());
        let v_zero = Array1::from_elem(self.k, G2::zero());

        let mut t_extended = usk.t_g2.clone();
        t_extended.push(Axis(0), t_zero.view()).unwrap();

        let mut t_tilde_extended = usk.t_tilde_g2.clone();
        t_tilde_extended.push(Axis(0), t_tilde_zero.view()).unwrap();

        let mut u_extended = usk.u_g2.clone();
        u_extended.push(Axis(0), u_zero.view()).unwrap();

        let mut v_extended = usk.v_g2.clone();
        v_extended.push(Axis(0), v_zero.view()).unwrap();

        let usk_extended = USK {
            identity: id_prime.clone(),
            t_g2: t_extended,
            t_tilde_g2: t_tilde_extended,
            u_g2: u_extended,
            v_g2: v_extended,
            u_tilde_g2: usk.u_tilde_g2.clone(),
            v_tilde_g2: usk.v_tilde_g2.clone(),
        };

        self.rerand_usk(&mut rng, mpk, id_prime, usk_extended)
    }

    fn encrypt(&self, mut rng: impl Rng, pk: &MPK, identity: Vec<String>) -> (CT, Gt) {
        let p = identity.len();

        let a = &pk.a_g1.slice(s![.., ..]);
        let r = random_vector(&mut rng, self.k);
        let c4_g1 = mul_mat_g1_vec_msm(&a, &r);

        let k_g1 = vector_dot_g1(&r, &pk.z_prime_g1);

        let mut c1_g1 = Array2::from_elem((p, 3 * self.k), G1::zero());
        let mut c2_g1 = Array2::from_elem((p, 2 * self.k), G1::zero());
        let mut c3_g1 = Array2::from_elem((p, 2 * self.k), G1::zero());

        for i in 0..p {
            let r_i = random_vector(&mut rng, self.k);

            mul_assign_mat_g1_vec_msm(&mut c2_g1.slice_mut(s![i, ..]), &a, &r_i);

            let hm_i = self.hash(&identity[0..i + 1]);

            let rows = 3 * self.k;
            let cols = self.k;
            let mut z_i_sum = Array2::from_elem((rows, cols), G1::zero());
            let z_i_sum_tmp = &mut z_i_sum.slice_mut(s![.., ..]);

            for (j, b) in hm_i.iter().enumerate() {
                let z_j_b = &pk.z_g1.slice(s![j, b as usize, .., ..]);
                add_assign_g1(z_i_sum_tmp, &z_j_b);
            }

            let tmp = &mut c1_g1.slice_mut(s![i, ..]);
            let z_i_sum_tmp = z_i_sum.slice(s![.., ..]);
            mul_assign_mat_g1_vec_msm(tmp, &z_i_sum_tmp, &r_i);

            let z_tilde_g1_0 = &pk.z_tilde_g1.slice(s![0, .., ..]);
            let tmp = &mut c3_g1.slice_mut(s![i, ..]);
            mul_assign_mat_g1_vec_msm(tmp, z_tilde_g1_0, &r_i);
            let z_tilde_g1_1 = &pk.z_tilde_g1.slice(s![1, .., ..]);
            let z_tilde2_r = mul_mat_g1_vec_msm(z_tilde_g1_1, &r);
            add_assign_vec_g1(tmp, &z_tilde2_r);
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

    fn decrypt(&self, _mpk: &MPK, usk: &USK, ct: &CT) -> Option<Gt> {
        let p = usk.t_g2.shape()[0];

        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        // assert_eq!(ct.c1_g1.shape()[0], p);
        // assert_eq!(ct.c2_g1.shape()[0], p);
        // assert_eq!(ct.c3_g1.shape()[0], p);

        let cap = p * 7 * self.k;
        let mut g1s = Vec::with_capacity(cap);
        let mut g2s = Vec::with_capacity(cap);

        for i in 0..p {
            let mut acc = Vec::with_capacity(2 * self.k);
            for j in 0..self.k {
                acc.push(usk.v_g2[[i, j]]);
            }
            for j in 0..self.k {
                acc.push(usk.u_g2[[i, j]]);
            }

            for l in 0..2 * self.k {
                g1s.push(ct.c2_g1[[i, l]]);
                g2s.push(acc[l]);
            }

            for l in 0..2 * self.k {
                g1s.push(-ct.c3_g1[[i, l]]);
                g2s.push(usk.t_tilde_g2[[i, l]]);
            }

            for l in 0..3 * self.k {
                g1s.push(-ct.c1_g1[[i, l]]);
                g2s.push(usk.t_g2[[i, l]]);
            }
        }

        g1s.extend_from_slice(&ct.c4_g1);

        g2s.extend_from_slice(&usk.v_tilde_g2);
        g2s.extend_from_slice(&usk.u_tilde_g2);

        Some(multi_pairing(&g1s, &g2s))
    }
}

fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let not_longer = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    not_longer && prefix_matches
}

impl UnboundedHIBE {
    pub fn rerand_usk(
        &self,
        mut rng: impl Rng,
        mpk: &MPK,
        identity: Vec<String>,
        mut usk: USK,
    ) -> USK {
        let dk = &mpk.delegation_key;
        let p = identity.len();

        let mut u_tilde_prime_g2 = usk.u_tilde_g2.clone();
        let mut v_tilde_prime_g2 = usk.v_tilde_g2.clone();

        for i in 0..p {
            let s_prime_i = random_vector(&mut rng, self.k);
            let s_tilde_prime_i = random_vector(&mut rng, self.k);

            let b_s = mul_mat_g2_vec_msm(&dk.b_g2.slice(s![.., ..]), &s_prime_i);
            let t_prime_i = &mut usk.t_g2.slice_mut(s![i, ..]);
            add_assign_vec_g2(t_prime_i, &b_s);

            let b_tilde_s = mul_mat_g2_vec_msm(&dk.b_tilde_g2.slice(s![.., ..]), &s_tilde_prime_i);
            let t_tilde_prime_i = &mut usk.t_tilde_g2.slice_mut(s![i, ..]);
            add_assign_vec_g2(t_tilde_prime_i, &b_tilde_s);

            let hid_i = self.hash(&identity[0..i + 1]);

            let u_i_prime = &mut usk.u_g2.slice_mut(s![i, ..]);
            for (j, b) in hid_i.iter().enumerate() {
                let d_s = mul_mat_g2_vec_msm(&dk.d_g2.slice(s![j, b as usize, .., ..]), &s_prime_i);
                add_assign_vec_g2(u_i_prime, &d_s);
            }
            let d_tilde1_s =
                mul_mat_g2_vec_msm(&dk.d_tilde_g2.slice(s![0, .., ..]), &s_tilde_prime_i);
            add_assign_vec_g2(u_i_prime, &d_tilde1_s);

            let v_i_prime = &mut usk.v_g2.slice_mut(s![i, ..]);
            for (j, b) in hid_i.iter().enumerate() {
                let e_s = mul_mat_g2_vec_msm(&dk.e_g2.slice(s![j, b as usize, .., ..]), &s_prime_i);
                add_assign_vec_g2(v_i_prime, &e_s);
            }
            let e_tilde1_s =
                mul_mat_g2_vec_msm(&dk.e_tilde_g2.slice(s![0, .., ..]), &s_tilde_prime_i);
            add_assign_vec_g2(v_i_prime, &e_tilde1_s);

            let d_tilde2_s =
                mul_mat_g2_vec_msm(&dk.d_tilde_g2.slice(s![1, .., ..]), &s_tilde_prime_i);
            u_tilde_prime_g2 = vector_add_g2(&u_tilde_prime_g2, &d_tilde2_s);

            let e_tilde2_s =
                mul_mat_g2_vec_msm(&dk.e_tilde_g2.slice(s![1, .., ..]), &s_tilde_prime_i);
            v_tilde_prime_g2 = vector_add_g2(&v_tilde_prime_g2, &e_tilde2_s);
        }

        usk.u_tilde_g2 = u_tilde_prime_g2;
        usk.v_tilde_g2 = v_tilde_prime_g2;
        usk
    }
}
