use std::{hint::black_box, time::Instant};

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};

use rand::thread_rng;

use ibe_schemes::curve::*;

pub fn bench_gt_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g1_rand", |b| b.iter(|| Gt::rand(&mut rng)));
}

pub fn bench_gt_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_add", |b| {
        b.iter_batched(
            || {
                let x = Gt::rand(&mut rng);
                let y = Gt::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_neg", |b| {
        b.iter_batched(|| Gt::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_gt_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_sub", |b| {
        b.iter_batched(
            || {
                let x = Gt::rand(&mut rng);
                let y = Gt::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_mul", |b| {
        b.iter_batched(
            || {
                let x = Gt::rand(&mut rng);
                let y = Gt::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_square(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_square", |b| {
        b.iter_batched(|| Gt::rand(&mut rng), |x| x.square(), BatchSize::SmallInput)
    });
}

pub fn bench_gt_div(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_div", |b| {
        b.iter_batched(
            || {
                let x = Gt::rand(&mut rng);
                let y = Gt::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x / y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_pow(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_pow", |b| {
        b.iter_batched(
            || {
                let x = Gt::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x.pow(y),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_pairing(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("gt_pairing", |b| {
        b.iter_batched(
            || {
                let x = G1::rand(&mut rng);
                let y = G2::rand(&mut rng);
                (x, y)
            },
            |(x, y)| pairing(x, y),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_gt_multi_pairing(c: &mut Criterion) {
    let mut rng = thread_rng();
    let mut group = c.benchmark_group("gt_multi_pairing");
    for size in [2 as usize, 3, 4, 5, 6, 7, 8, 9, 10].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_custom(|n| {
                let xs = (0..size).map(|_| G1::rand(&mut rng)).collect::<Vec<_>>();
                let ys = (0..size).map(|_| G2::rand(&mut rng)).collect::<Vec<_>>();
                let mut res = Gt::generator();
                let start = Instant::now();
                for _ in 0..n {
                    res = multi_pairing(&xs, &ys);
                }
                let time = start.elapsed();
                let _ = black_box(res);
                time
            })
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_gt_rand,
    bench_gt_add,
    bench_gt_neg,
    bench_gt_sub,
    bench_gt_mul,
    bench_gt_square,
    bench_gt_div,
    bench_gt_pow,
    bench_gt_pairing,
    bench_gt_multi_pairing,
);
criterion_main!(benches);
