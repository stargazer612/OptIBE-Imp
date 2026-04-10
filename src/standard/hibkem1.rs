use bit_vec::BitVec;

use crate::HIBEScheme;
use crate::blake3::blake3_hash_to_bits;
use crate::field_utils::*;
use crate::standard::affine_mac_levels1::{
    AffineMacLevels1, AffineMacLevels1SecretKey, AffineMacLevels1Tag,
};

use crate::curve::*;
use crate::nd_math::*;

pub struct MPK {
    // a_g1[[r, c]]
    //  r: 0..2k (row of matrix)
    //  c: 0..k (column of matrix)
    a_g1: Array2<G1>,

    // z_g1[[h, b, r, c]]
    //  h: 0..max_levels*(max_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    z_g1: Array4<G1>,

    z_prime_g1: Vector<G1>,
    delegation_key: DK,
}

struct DK {
    // b_g2[[r, c]]
    //  r: 0..3k (row of matrix)
    //  c: 0..k (column of matrix)
    b_g2: Array2<G2>,

    // d_g2[[h, b, r, c]]
    //  h: 0..max_levels*(max_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    d_g2: Array4<G2>,

    // e_g2[[h, b, r, c]]
    //  h: 0..max_levels*(max_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..k (column of matrix)
    e_g2: Array4<G2>,
}

pub struct MSK {
    sk_mac: AffineMacLevels1SecretKey,

    // y_matrices[[h, b, r, c]]
    //  h: 0..max_levels*(max_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  r: 0..k (row of matrix)
    //  c: 0..3k (column of matrix)
    y_matrices: Array4<Fr>,

    y_prime: Vector<Fr>,
}

pub struct USK {
    pub identity: Vec<String>,
    t_g2: Vector<G2>,
    u_g2: Vector<G2>,
    v_g2: Vector<G2>,
    delegation_key: UDK,
}

struct UDK {
    // d_g2[[h, b, n]]
    //  h: 0..spare_levels*(spare_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  n: 0..k (entry in vector)
    d_g2: Array3<G2>,

    // e_g2[[h, b, n]]
    //  h: 0..spare_levels*(spare_levels+1)*id_len/2 (see `MAC.lin_idx` function)
    //  b: 0..2 (bit 0 or 1)
    //  n: 0..k (entry in vector)
    e_g2: Array3<G2>,
}

pub struct CT {
    pub identity: Vec<String>,
    c0_g1: Vector<G1>,
    c1_g1: Vector<G1>,
}

// Reference: https://eprint.iacr.org/2020/146.pdf (page 89, figure 37)
pub struct HIBKEM1 {
    k: usize,
    max_levels: usize,
    id_len: usize,
    mac: AffineMacLevels1,
}

impl HIBKEM1 {
    pub fn new(k: usize, max_levels: usize, id_len: usize) -> Self {
        Self {
            k,
            max_levels,
            id_len,
            mac: AffineMacLevels1::new(k, max_levels, id_len),
        }
    }
}

impl HIBEScheme for HIBKEM1 {
    type MPK = MPK;
    type MSK = MSK;
    type USK = USK;
    type CT = CT;

    fn name(&self) -> String {
        format!(
            "hibkem1(k={}, max_levels={}, id_len={})",
            self.k, self.max_levels, self.id_len
        )
    }

    fn setup(&self, mut rng: impl Rng) -> (MSK, MPK) {
        let sk_mac = self.mac.gen_mac(&mut rng);

        let a = Array2::from_shape_simple_fn((2 * self.k, self.k), || Fr::rand(&mut rng));

        let max_h = self.max_levels * (self.max_levels + 1) * self.id_len / 2;
        let y_matrices =
            Array4::from_shape_simple_fn((max_h, 2, self.k, 3 * self.k), || Fr::rand(&mut rng));

        let mut d = Array4::from_elem((max_h, 2, self.k, self.k), Fr::zero());
        let mut e = Array4::from_elem((max_h, 2, self.k, self.k), Fr::zero());
        let mut z = Array4::from_elem((max_h, 2, 3 * self.k, self.k), Fr::zero());

        for i in 1..=self.max_levels {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                for b in 0..2 {
                    let h = self.mac.lin_idx(i, j);
                    let y_mat = &y_matrices.slice(s![h, b, .., ..]);
                    let x_mat = &sk_mac.x_matrices.slice(s![h, b, .., ..]);

                    let a_mat = &a.slice(s![.., ..]);
                    let b_mat = &sk_mac.b.slice(s![.., ..]);

                    let z_mat = &mut z.slice_mut(s![h, b, .., ..]);
                    transpose_hcat_mul_assign(z_mat, y_mat, x_mat, a_mat);

                    let d_b = &mut d.slice_mut(s![h, b, .., ..]);
                    mul_assign_mat_fr(d_b, x_mat, b_mat);

                    let e_b = &mut e.slice_mut(s![h, b, .., ..]);
                    mul_assign_mat_fr(e_b, y_mat, b_mat);
                }
            }
        }

        let y_prime = random_vector(&mut rng, self.k);
        let z_field = transpose_hcat_vec_mul(&y_prime, &sk_mac.x_prime, &a.slice(s![.., ..]));
        let z_prime_g1 = G1::batch_lift(&z_field);

        let (raw_b, offset) = sk_mac.b.clone().into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_b);
        let b_g2 = Array2::from_shape_vec((3 * self.k, self.k), tmp).unwrap();

        let (raw_a, offset) = a.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_a);
        let a_g1 = Array2::from_shape_vec((2 * self.k, self.k), tmp).unwrap();

        let (raw_d, offset) = d.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_d);
        let d_g2 = Array4::from_shape_vec((max_h, 2, self.k, self.k), tmp).unwrap();

        let (raw_e, offset) = e.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G2::batch_lift(&raw_e);
        let e_g2 = Array4::from_shape_vec((max_h, 2, self.k, self.k), tmp).unwrap();

        let (raw_z, offset) = z.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0));
        let tmp = G1::batch_lift(&raw_z);
        let z_g1 = Array4::from_shape_vec((max_h, 2, 3 * self.k, self.k), tmp).unwrap();

        let dk = DK { b_g2, d_g2, e_g2 };
        let pk = MPK {
            a_g1,
            z_g1,
            z_prime_g1,
            delegation_key: dk,
        };
        let sk = MSK {
            sk_mac,
            y_matrices,
            y_prime,
        };

        (sk, pk)
    }

    fn keygen(&self, mut rng: impl Rng, msk: &MSK, identity: Vec<String>) -> USK {
        let p = identity.len();
        assert!(p > 0 && p <= self.max_levels);

        let tag: AffineMacLevels1Tag = self.mac.tag(&mut rng, &msk.sk_mac, identity.clone());
        let t_field = tag.t_field;
        let t_g2 = tag.t_g2;
        let u_g2 = tag.u_g2;

        let mut v = msk.y_prime.clone();

        let mut id_bits = BitVec::with_capacity(p * self.id_len);
        identity
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        for i in 1..=p {
            for j in 1..=(i * self.id_len) {
                let b = id_bits[j - 1];
                let h = self.mac.lin_idx(i, j);
                let y_t = mul_vec(&msk.y_matrices.slice(s![h, b as usize, .., ..]), &t_field);
                v = vector_add(&v, &y_t);
            }
        }

        let v_g2 = vector_lift_g2(&v);

        let max_h = self.max_levels * (self.max_levels + 1) * self.id_len / 2;
        let used_h = p * (p + 1) * self.id_len / 2;
        let spare_h = max_h - used_h;
        let mut d = Array3::from_elem((spare_h, 2, self.k), Fr::zero());
        let mut e = Array3::from_elem((spare_h, 2, self.k), Fr::zero());

        for i in (p + 1)..=self.max_levels {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                for b in 0..=1 {
                    let h = self.mac.lin_idx(i, j);
                    let h_shifted = self.mac.lin_idx(i, j) - used_h;

                    let x_mat = &msk.sk_mac.x_matrices.slice(s![h, b, .., ..]);
                    let d_field = &mut d.slice_mut(s![h_shifted, b, ..]);
                    mul_assign_vec_fr(d_field, &x_mat, &t_field);

                    let e_field = &mut e.slice_mut(s![h_shifted, b, ..]);
                    let y_mat = &msk.y_matrices.slice(s![h, b, .., ..]);
                    mul_assign_vec_fr(e_field, y_mat, &t_field);
                }
            }
        }

        let (raw_d, offset) = d.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0) || raw_d.is_empty() && offset.is_none());
        let tmp = G2::batch_lift(&raw_d);
        let d_g2 = Array3::from_shape_vec((spare_h, 2, self.k), tmp).unwrap();

        let (raw_e, offset) = e.into_raw_vec_and_offset();
        assert!(offset.is_some_and(|o| o == 0) || raw_d.is_empty() && offset.is_none());
        let tmp = G2::batch_lift(&raw_e);
        let e_g2 = Array3::from_shape_vec((spare_h, 2, self.k), tmp).unwrap();

        let udk = UDK { d_g2, e_g2 };
        let usk = USK {
            identity,
            t_g2,
            u_g2,
            v_g2,
            delegation_key: udk,
        };

        usk
    }

    fn delegate(&self, mut rng: impl Rng, mpk: &MPK, usk: &USK, id_extension: String) -> USK {
        let identity = usk.identity.clone();
        let p = identity.len();
        assert!(p > 0 && p < self.max_levels);

        let dk = &mpk.delegation_key;
        let udk = &usk.delegation_key;

        let s_prime = random_vector(&mut rng, self.k);

        let bs_prime = mul_mat_g2_vec_msm(&dk.b_g2.slice(s![.., ..]), &s_prime);
        let t_prime_g2 = vector_add_g2(&usk.t_g2, &bs_prime);

        let mut id_prime = identity.clone();
        id_prime.push(id_extension);

        let mut u_prime_g2 = usk.u_g2.clone();

        let mut id_bits = BitVec::with_capacity(p * self.id_len);
        id_prime
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        let num_j = (p + 1) * self.id_len;
        for j in 1..=num_j {
            let b = id_bits[j - 1];
            let h = self.mac.lin_idx(1, j);
            add_assign_vec_g2_from_view(&mut u_prime_g2, &udk.d_g2.slice(s![h, b as usize, ..]));
        }

        for i in 1..=(p + 1) {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let h = self.mac.lin_idx(i, j);
                let d_cap_g2 = &dk.d_g2.slice(s![h, b as usize, .., ..]);
                let d_cap_s_prime = mul_mat_g2_vec_msm(d_cap_g2, &s_prime);
                u_prime_g2 = vector_add_g2(&u_prime_g2, &d_cap_s_prime);
            }
        }

        let mut v_prime_g2 = usk.v_g2.clone();

        let num_j_p1 = (p + 1) * self.id_len;
        for j in 1..=num_j_p1 {
            let b = id_bits[j - 1];
            let h = self.mac.lin_idx(1, j);
            add_assign_vec_g2_from_view(&mut v_prime_g2, &udk.e_g2.slice(s![h, b as usize, ..]));
        }

        for i in 1..=(p + 1) {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let h = self.mac.lin_idx(i, j);
                let e_cap_g2 = &dk.e_g2.slice(s![h, b as usize, .., ..]);
                let e_cap_s_prime = mul_mat_g2_vec_msm(e_cap_g2, &s_prime);
                v_prime_g2 = vector_add_g2(&v_prime_g2, &e_cap_s_prime);
            }
        }

        //udk
        let max_h = self.max_levels * (self.max_levels + 1) * self.id_len / 2;
        let used_h = (p + 1) * (p + 2) * self.id_len / 2;
        let spare_h = max_h - used_h;
        let mut d_prime = Array3::from_elem((spare_h, 2, self.k), G2::zero());
        let mut e_prime = Array3::from_elem((spare_h, 2, self.k), G2::zero());

        let mut h_shifted = (p + 1) * self.id_len;
        for i in (p + 2)..=self.max_levels {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                for b in 0..=1 {
                    let h = self.mac.lin_idx(i, j);
                    let h_prime = h - used_h;
                    let d_prime = &mut d_prime.slice_mut(s![h_prime, b, ..]);
                    add_assign_views_g2(d_prime, &udk.d_g2.slice(s![h_shifted, b, ..]));

                    let d_cap_g2 = &dk.d_g2.slice(s![h, b, .., ..]);
                    let d_cap_s_prime_g2 = mul_mat_g2_vec_msm(d_cap_g2, &s_prime);
                    add_assign_vec_g2(d_prime, &d_cap_s_prime_g2);

                    let e_prime = &mut e_prime.slice_mut(s![h_prime, b, ..]);
                    add_assign_views_g2(e_prime, &udk.e_g2.slice(s![h_shifted, b, ..]));

                    let e_cap_g2 = &dk.e_g2.slice(s![h, b as usize, .., ..]);
                    let e_cap_s_prime = mul_mat_g2_vec_msm(e_cap_g2, &s_prime);
                    add_assign_vec_g2(e_prime, &e_cap_s_prime);
                }
                h_shifted += 1;
            }
        }

        let udk_prime = UDK {
            d_g2: d_prime,
            e_g2: e_prime,
        };
        let usk_prime = USK {
            identity: id_prime,
            t_g2: t_prime_g2,
            u_g2: u_prime_g2,
            v_g2: v_prime_g2,
            delegation_key: udk_prime,
        };

        usk_prime
    }

    fn encrypt(&self, mut rng: impl Rng, pk: &MPK, identity: Vec<String>) -> (CT, Gt) {
        let p = identity.len();
        assert!(p > 0 && p <= self.max_levels);

        let r = random_vector(&mut rng, self.k);
        let c0_g1 = mul_mat_g1_vec_msm(&pk.a_g1.slice(s![.., ..]), &r);

        let n = 3 * self.k;
        let mut z_i_sum = Array2::from_elem((n, self.k), G1::zero());

        let mut id_bits = BitVec::with_capacity(p * self.id_len);
        identity
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        for i in 1..=p {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                let b = id_bits[j - 1];
                let h = self.mac.lin_idx(i, j);
                let z_i_sum = &mut z_i_sum.slice_mut(s![.., ..]);
                let z_i_j = &pk.z_g1.slice(s![h, b as usize, .., ..]);
                add_assign_g1(z_i_sum, z_i_j);
            }
        }

        let z_i_sum = z_i_sum.slice(s![.., ..]);
        let c1_g1 = mul_mat_g1_vec_msm(&z_i_sum, &r);

        let k_g1 = vector_dot_g1(&r, &pk.z_prime_g1);
        let k_t = pairing(k_g1, G2::generator());

        let ct = CT {
            identity,
            c0_g1,
            c1_g1,
        };

        (ct, k_t)
    }

    fn decrypt(&self, mpk: &MPK, usk: &USK, ct: &CT) -> Option<Gt> {
        if !can_decrypt(&usk.identity, &ct.identity) {
            return None;
        }

        let mut usk = USK {
            identity: usk.identity.clone(),
            t_g2: usk.t_g2.clone(),
            u_g2: usk.u_g2.clone(),
            v_g2: usk.v_g2.clone(),
            delegation_key: UDK {
                d_g2: usk.delegation_key.d_g2.clone(),
                e_g2: usk.delegation_key.e_g2.clone(),
            },
        };

        if usk.identity.len() < ct.identity.len() {
            for depth in usk.identity.len()..ct.identity.len() {
                usk = self.delegate_no_rand(mpk, &usk, ct.identity[depth].clone())
            }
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

impl HIBKEM1 {
    fn delegate_no_rand(&self, _mpk: &MPK, usk: &USK, id_extension: String) -> USK {
        let identity = usk.identity.clone();
        let p = identity.len();
        assert!(p > 0 && p < self.max_levels);

        let udk = &usk.delegation_key;

        let t_prime_g2 = usk.t_g2.clone();

        let mut id_prime = identity.clone();
        id_prime.push(id_extension);

        let mut id_bits = BitVec::with_capacity(p * self.id_len);
        id_prime
            .iter()
            .map(|m| blake3_hash_to_bits(m.as_bytes(), self.id_len))
            .for_each(|mut bv| id_bits.append(&mut bv));

        let mut u_prime_g2 = usk.u_g2.clone();
        let num_j = (p + 1) * self.id_len;
        for j in 1..=num_j {
            let b = id_bits[j - 1];
            let h = self.mac.lin_idx(1, j);
            add_assign_vec_g2_from_view(&mut u_prime_g2, &udk.d_g2.slice(s![h, b as usize, ..]));
        }

        let mut v_prime_g2 = usk.v_g2.clone();
        let num_j_p1 = (p + 1) * self.id_len;
        for j in 1..=num_j_p1 {
            let b = id_bits[j - 1];
            let h = self.mac.lin_idx(1, j);
            add_assign_vec_g2_from_view(&mut v_prime_g2, &udk.e_g2.slice(s![h, b as usize, ..]));
        }

        //udk
        let max_h = self.max_levels * (self.max_levels + 1) * self.id_len / 2;
        let used_h = (p + 1) * (p + 2) * self.id_len / 2;
        let spare_h = max_h - used_h;
        let mut d_prime = Array3::from_elem((spare_h, 2, self.k), G2::zero());
        let mut e_prime = Array3::from_elem((spare_h, 2, self.k), G2::zero());

        let mut h_shifted = (p + 1) * self.id_len;
        for i in (p + 2)..=self.max_levels {
            let num_j = i * self.id_len;
            for j in 1..=num_j {
                for b in 0..=1 {
                    let h = self.mac.lin_idx(i, j);
                    let h_prime = h - used_h;
                    let d_prime = &mut d_prime.slice_mut(s![h_prime, b, ..]);
                    add_assign_views_g2(d_prime, &udk.d_g2.slice(s![h_shifted, b, ..]));

                    let e_prime = &mut e_prime.slice_mut(s![h_prime, b, ..]);
                    add_assign_views_g2(e_prime, &udk.e_g2.slice(s![h_shifted, b, ..]));
                }
                h_shifted += 1;
            }
        }

        let udk_prime = UDK {
            d_g2: d_prime,
            e_g2: e_prime,
        };
        let usk_prime = USK {
            identity: id_prime,
            t_g2: t_prime_g2,
            u_g2: u_prime_g2,
            v_g2: v_prime_g2,
            delegation_key: udk_prime,
        };

        usk_prime
    }
}

fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let not_longer = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    not_longer && prefix_matches
}
