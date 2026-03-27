use criterion::{Criterion, criterion_group, criterion_main};

use ibe_schemes::pes::a_lostw::*;

mod common;
use common::*;

const DEPTHS: [usize; 9] = [1, 2, 5, 10, 15, 20, 50, 100, 250];
const ID_SIZE: usize = 5;

pub fn bench_a_lostw_setup(c: &mut Criterion) {
    bench_hibe_scheme_setup(ALOSTW::new(), c);
}

pub fn bench_a_lostw_keygen(c: &mut Criterion) {
    bench_hibe_scheme_keygen(ALOSTW::new(), &DEPTHS, ID_SIZE, c);
}

pub fn bench_a_lostw_encrypt(c: &mut Criterion) {
    bench_hibe_scheme_encrypt(ALOSTW::new(), &DEPTHS, ID_SIZE, c);
}

pub fn bench_a_lostw_decrypt(c: &mut Criterion) {
    bench_hibe_scheme_decrypt(ALOSTW::new(), &DEPTHS, ID_SIZE, c);
}

pub fn bench_a_lostw_delegate(c: &mut Criterion) {
    bench_hibe_scheme_delegate(ALOSTW::new(), &DEPTHS, ID_SIZE, c);
}

criterion_group!(
    benches,
    bench_a_lostw_setup,
    bench_a_lostw_keygen,
    bench_a_lostw_encrypt,
    bench_a_lostw_decrypt,
    bench_a_lostw_delegate
);
criterion_main!(benches);
