use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

use rand::thread_rng;

use ibe_schemes::curve::*;

pub fn bench_fr_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_rand", |b| b.iter(|| Fr::rand(&mut rng)));
}

pub fn bench_fr_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_add", |b| {
        b.iter_batched(
            || {
                let x = Fr::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_fr_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_neg", |b| {
        b.iter_batched(|| Fr::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_fr_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_sub", |b| {
        b.iter_batched(
            || {
                let x = Fr::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_fr_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_mul", |b| {
        b.iter_batched(
            || {
                let x = Fr::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_fr_square(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_square", |b| {
        b.iter_batched(|| Fr::rand(&mut rng), |x| x.square(), BatchSize::SmallInput)
    });
}

pub fn bench_fr_inv(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_inv", |b| {
        b.iter_batched(
            || Fr::rand(&mut rng),
            |x| x.inverse(),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_fr_div(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("fr_div", |b| {
        b.iter_batched(
            || {
                let x = Fr::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x / y,
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(
    benches,
    bench_fr_rand,
    bench_fr_add,
    bench_fr_neg,
    bench_fr_sub,
    bench_fr_mul,
    bench_fr_square,
    bench_fr_inv,
    bench_fr_div,
);
criterion_main!(benches);
