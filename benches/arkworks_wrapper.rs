use std::{hint::black_box, time::Instant};

use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};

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

fn rand_string(len: usize) -> String {
    let mut rng = thread_rng();
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())] as char)
        .collect()
}

pub fn bench_g1_hash(c: &mut Criterion) {
    let str_len = 10;
    c.bench_function("g1_fdh", |b| {
        b.iter_batched(
            || rand_string(str_len),
            |x| hash_to_g1(&x),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_rand", |b| b.iter(|| G2::rand(&mut rng)));
}

pub fn bench_g2_affine_rand(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_affine_rand", |b| b.iter(|| G2Affine::rand(&mut rng)));
}

pub fn bench_g2_to_affine(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_to_affine", |b| {
        b.iter_batched(
            || G2::rand(&mut rng),
            |x| x.into_affine(),
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_to_projective(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_to_projective", |b| {
        b.iter_batched(
            || G2Affine::rand(&mut rng),
            |x| {
                let y: G2 = x.into();
                y
            },
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_add", |b| {
        b.iter_batched(
            || {
                let x = G2::rand(&mut rng);
                let y = G2::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_affine_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_affine_add", |b| {
        b.iter_batched(
            || {
                let x = G2Affine::rand(&mut rng);
                let y = G2Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x + y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_mixed_add(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_mixed_add", |b| {
        b.iter_batched(
            || {
                let x = G2::rand(&mut rng);
                let y = G2Affine::rand(&mut rng);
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

pub fn bench_g2_double(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_double", |b| {
        b.iter_batched(|| G2::rand(&mut rng), |x| x.double(), BatchSize::SmallInput)
    });
}

pub fn bench_g2_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_neg", |b| {
        b.iter_batched(|| G2::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_g2_affine_neg(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_affine_neg", |b| {
        b.iter_batched(|| G2Affine::rand(&mut rng), |x| -x, BatchSize::SmallInput)
    });
}

pub fn bench_g2_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_sub", |b| {
        b.iter_batched(
            || {
                let x = G2::rand(&mut rng);
                let y = G2::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_affine_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_affine_sub", |b| {
        b.iter_batched(
            || {
                let x = G2Affine::rand(&mut rng);
                let y = G2Affine::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x - y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_mixed_sub(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_mixed_sub", |b| {
        b.iter_batched(
            || {
                let x = G2::rand(&mut rng);
                let y = G2Affine::rand(&mut rng);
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

pub fn bench_g2_scalar_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_scalar_mul", |b| {
        b.iter_batched(
            || {
                let x = G2::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_affine_scalar_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    c.bench_function("g2_affine_scalar_", |b| {
        b.iter_batched(
            || {
                let x = G2Affine::rand(&mut rng);
                let y = Fr::rand(&mut rng);
                (x, y)
            },
            |(x, y)| x * y,
            BatchSize::SmallInput,
        )
    });
}

pub fn bench_g2_msm(c: &mut Criterion) {
    let mut rng = thread_rng();
    let mut group = c.benchmark_group("g2_msm");
    group.measurement_time(Duration::new(10, 0));
    for size in [2 as usize, 3, 4, 5, 6, 7, 8, 9, 10].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let xs = (0..size).map(|_| G2::rand(&mut rng)).collect::<Vec<_>>();
                    let ys = (0..size).map(|_| Fr::rand(&mut rng)).collect::<Vec<_>>();
                    (xs, ys)
                },
                |(xs, ys)| G2::msm(&xs, &ys),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

pub fn bench_g2_batch_mul(c: &mut Criterion) {
    let mut rng = thread_rng();
    let mut group = c.benchmark_group("g2_batch_mul");
    group.measurement_time(Duration::new(10, 0));
    for size in [2 as usize, 3, 4, 5, 8, 10, 12, 16, 20].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let x = G2::rand(&mut rng);
                    let ys = (0..size).map(|_| Fr::rand(&mut rng)).collect::<Vec<_>>();
                    (x, ys)
                },
                |(x, ys)| G2::batch_mul(x, &ys),
                BatchSize::SmallInput,
            )
        });
    }
    group.finish();
}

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
    bench_fr_rand,
    bench_fr_add,
    bench_fr_neg,
    bench_fr_sub,
    bench_fr_mul,
    bench_fr_square,
    bench_fr_inv,
    bench_fr_div,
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
    bench_g1_hash,
    bench_g2_rand,
    bench_g2_affine_rand,
    bench_g2_to_affine,
    bench_g2_to_projective,
    bench_g2_add,
    bench_g2_affine_add,
    bench_g2_mixed_add,
    bench_g2_double,
    bench_g2_neg,
    bench_g2_affine_neg,
    bench_g2_sub,
    bench_g2_affine_sub,
    bench_g2_mixed_sub,
    bench_g2_scalar_mul,
    bench_g2_affine_scalar_mul,
    bench_g2_msm,
    bench_g2_batch_mul,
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
