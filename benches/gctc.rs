use criterion::{Criterion, criterion_group, criterion_main};

use ibe_schemes::pes::gctc::*;

mod common;
use common::*;

const DEPTHS: [usize; 9] = [1, 2, 5, 10, 15, 20, 50, 100, 250];
const ID_SIZE: usize = 5;
const PARTITION_SIZE: usize = 4;

pub fn bench_gctc_setup(c: &mut Criterion) {
    bench_hibe_scheme_setup(GCTC::new(PARTITION_SIZE), c);
}

pub fn bench_gctc_keygen(c: &mut Criterion) {
    bench_hibe_scheme_keygen(GCTC::new(PARTITION_SIZE), &DEPTHS, ID_SIZE, c);
}

pub fn bench_gctc_encrypt(c: &mut Criterion) {
    bench_hibe_scheme_encrypt(GCTC::new(PARTITION_SIZE), &DEPTHS, ID_SIZE, c);
}

pub fn bench_gctc_decrypt(c: &mut Criterion) {
    bench_hibe_scheme_decrypt(GCTC::new(PARTITION_SIZE), &DEPTHS, ID_SIZE, c);
}

pub fn bench_gctc_delegate(c: &mut Criterion) {
    bench_hibe_scheme_delegate(GCTC::new(PARTITION_SIZE), &DEPTHS, ID_SIZE, c);
}

criterion_group!(
    benches,
    bench_gctc_setup,
    bench_gctc_keygen,
    bench_gctc_encrypt,
    bench_gctc_decrypt,
    bench_gctc_delegate
);
criterion_main!(benches);
