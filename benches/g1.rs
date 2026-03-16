use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};

use rand::thread_rng;

use ibe_schemes::curve::*;

pub fn bench_g1_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_rand", |b| b.iter(|| G1::rand(&mut rng)));
}

pub fn bench_g1_affine_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_affine_rand", |b| b.iter(|| G1Affine::rand(&mut rng)));
}

pub fn bench_g1_to_affine(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_to_affine", |b| {
        b.iter_batched(
            || G1::rand(&mut rng),
            |x| x.into_affine(),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_to_projective(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_to_projective", |b| {
        b.iter_batched(
            || G1Affine::rand(&mut rng),
            |x| {
                let y: G1 = x.into();
                y
            },
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_add", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = G1::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_affine_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_affine_add", |b| {
        b.iter_batched(
            || {
                let x = G1Affine::rand(&mut rng);
                let y = G1Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_mixed_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_mixed_add", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = G1Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| {
                let tmp = x + y;
                tmp
            },
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_double(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_double", |b| {
        b.iter_batched(|| G1::rand(&mut rng), |x| x.double(), BatchSize::SmallInput)
    });
}

pub fn bench_g1_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_neg", |b| {
        b.iter_batched(|| G1::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_g1_affine_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_affine_neg", |b| {
        b.iter_batched(|| G1Affine::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_g1_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_sub", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = G1::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_affine_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_affine_sub", |b| {
        b.iter_batched(
            || {
                let x = G1Affine::rand(&mut rng);
                let y = G1Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_mixed_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_mixed_sub", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = G1Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| {
                let tmp = x - y;
                tmp
            },
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_scalar_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_scalar_mul", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_affine_scalar_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_affine_scalar_", |b| {
        b.iter_batched(
            || {
                let x = G1Affine::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g1_msm(c: &mut Criterion) {
    let mut rng = thread_rng();
    let mut group = c.benchmark_group("g1_msm");
    group.measurement_time(Duration::new(10, 0));
    for size in [2 as usize, 3, 4, 5, 6, 7, 8, 9, 10].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let xs = (0..size).map(|_| G1::rand(&mut rng)).collect::<Vec<_>>();
                    let ys = (0..size).map(|_| Fr::rand(&mut rng)).collect::<Vec<_>>();
                    (xs, ys)
                },
                |(xs, ys)| G1::msm(&xs, &ys),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

pub fn bench_g1_batch_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    let mut group = c.benchmark_group("g1_batch_mul");
    group.measurement_time(Duration::new(10, 0));
    for size in [2 as usize, 3, 4, 5, 8, 10, 12, 16, 20].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let x = G1::rand(&mut rng);
                    let ys = (0..size).map(|_| Fr::rand(&mut rng)).collect::<Vec<_>>();
                    (x, ys)
                },
                |(x, ys)| G1::batch_mul(x, &ys),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_g1_rand,
    bench_g1_affine_rand,
    bench_g1_to_affine,
    bench_g1_to_projective,
    bench_g1_add,
    bench_g1_affine_add,
    bench_g1_mixed_add,
    bench_g1_double,
    bench_g1_neg,
    bench_g1_affine_neg,
    bench_g1_sub,
    bench_g1_affine_sub,
    bench_g1_mixed_sub,
    bench_g1_scalar_mul,
    bench_g1_affine_scalar_mul,
    bench_g1_msm,
    bench_g1_batch_mul,
);
criterion_main!(benches);
