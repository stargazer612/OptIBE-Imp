use ark_bls12_381::Bls12_381;
use ark_ec::{PrimeGroup, pairing::Pairing};

use ibe_schemes::curve::*;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

use rand::thread_rng;

pub fn bench_gt_gen_custom(c: &mut Criterion) {
    c.bench_function("Gt::generator() (custom)", |b| b.iter(|| Gt::generator()));
}

pub fn bench_gt_gen_arkworks(c: &mut Criterion) {
    c.bench_function("Gt::generator (arkworks))", |b| {
        b.iter_batched(
            || {
                let g1 = ark_bls12_381::G1Projective::generator();
                let g2 = ark_bls12_381::G2Projective::generator();
                (g1, g2)
            },
            |(g1, g2)| Bls12_381::pairing(g1, g2).0,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_scalar_mul_custom(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_scalar_mul (custom)", |b| {
        b.iter_batched(
            || {
                let g2 = G2::rand(&mut rng);
                let x = Fr::rand(&mut rng);
                (g2, x)
            },
            |(g2, x)| g2 * x,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_scalar_mul_arkworks(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_scalar_mul (arkworks)", |b| {
        b.iter_batched(
            || {
                let g2 = ark_bls12_381::G2Projective::rand(&mut rng);
                let x = ark_bls12_381::Fr::rand(&mut rng);
                (g2, x)
            },
            |(g2, x)| g2 * x,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_pow_custom(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_pow (custom)", |b| {
        b.iter_batched(
            || {
                let gt = Gt::rand(&mut rng);
                let x = Fr::rand(&mut rng);
                (gt, x)
            },
            |(gt, x)| gt.pow(x),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_pow_arkworks(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_pow (arkworks)", |b| {
        b.iter_batched(
            || {
                let gt = ark_bls12_381::Fq12::rand(&mut rng);
                let x = ark_bls12_381::Fr::rand(&mut rng);
                (gt, x)
            },
            |(gt, x)| gt.pow(x.into_bigint()),
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_gt_gen_custom,
    bench_gt_gen_arkworks,
    bench_g2_scalar_mul_custom,
    bench_g2_scalar_mul_arkworks,
    bench_gt_pow_custom,
    bench_gt_pow_arkworks,
);
criterion_main!(benches);
