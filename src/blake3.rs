use bit_vec::BitVec;
use blake3;

use digest::{FixedOutput, FixedOutputReset, Output, OutputSizeUser, Reset, Update, typenum};

pub struct Blake3(blake3::Hasher);

pub fn blake3_hash(input: &String, num_bits: usize) -> BitVec {
    assert!(num_bits <= 256);
    let hash_bytes = Blake3::default().hash(input.as_bytes());
    let mut bits = BitVec::from_bytes(&hash_bytes);
    bits.truncate(num_bits);
    bits
}

pub fn blake3_hash_multi(inputs: &[String], num_bits: usize) -> BitVec {
    assert!(num_bits <= 256);
    let mut bytes = Vec::new();
    for i in inputs {
        bytes.extend_from_slice(i.as_bytes());
    }
    let hash_bytes = Blake3::default().hash(&bytes);
    let mut bits = BitVec::from_bytes(&hash_bytes);
    bits.truncate(num_bits);
    bits
}

impl Blake3 {
    pub fn hash(&self, input: &[u8]) -> [u8; 32] {
        blake3::hash(input).as_bytes().clone()
    }
}

impl Default for Blake3 {
    fn default() -> Self {
        Self {
            0: blake3::Hasher::default(),
        }
    }
}

impl Clone for Blake3 {
    fn clone(&self) -> Self {
        Self { 0: self.0.clone() }
    }
}

impl Update for Blake3 {
    fn update(&mut self, data: &[u8]) {
        self.0.update(data);
    }
}

impl FixedOutput for Blake3 {
    fn finalize_into(self, out: &mut Output<Self>) {
        let hash = self.0.finalize().as_bytes().clone();
        for i in 0..32 {
            out[i] = hash[i];
        }
    }
}

impl OutputSizeUser for Blake3 {
    type OutputSize = typenum::U32;
}

impl Reset for Blake3 {
    fn reset(&mut self) {
        self.0.reset();
    }
}

impl FixedOutputReset for Blake3 {
    fn finalize_into_reset(&mut self, out: &mut Output<Self>) {
        self.clone().finalize_into(out);
        self.reset();
    }
}
