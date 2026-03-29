// use criterion::{Criterion, criterion_group, criterion_main};

// use std::hint::black_box as bb;

// use rand::thread_rng;
// use ibe_schemes::*;

// pub fn bench_hibkem2_new(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;

//     c.bench_function("hibkem2_new", |b| {
//         b.iter(|| HIBKEM2::new(bb(k), bb(max_levels), bb(identity_len)))
//     });
// }

// pub fn bench_hibkem2_setup(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM2::new(k, max_levels, identity_len);

//     c.bench_function("hibkem2_setup", |b| b.iter(|| hibkem.setup()));
// }

// pub fn bench_hibkem2_extract(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM2::new(k, max_levels, identity_len);
//     let (_pk, _dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     c.bench_function("hibkem2_extract", |b| {
//         b.iter(|| hibkem.extract(bb(&sk), bb(&id)))
//     });
// }

// pub fn bench_hibkem2_delegate(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM2::new(k, max_levels, identity_len);
//     let (_pk, dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     let id_l3 = id[0..3].to_vec();
//     let usk = hibkem.extract(&sk, &id_l3);

//     c.bench_function("hibkem2_delegate", |b| {
//         b.iter(|| hibkem.delegate(bb(&dk), bb(&usk), bb(&id_l3), bb(id[3].clone())))
//     });
// }

// pub fn bench_hibkem2_encrypt(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM2::new(k, max_levels, identity_len);
//     let (pk, _dk, _sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     c.bench_function("hibkem2_encrypt", |b| {
//         b.iter(|| hibkem.encrypt(bb(&pk), bb(&id)))
//     });
// }

// pub fn bench_hibkem2_decrypt(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM2::new(k, max_levels, identity_len);
//     let (pk, _dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     let usk = hibkem.extract(&sk, &id);
//     let (_, ct) = hibkem.encrypt(&pk, &id);
//     c.bench_function("hibkem2_decrypt", |b| {
//         b.iter(|| hibkem.decrypt(bb(&usk), bb(&ct)))
//     });
// }

// criterion_group!(
//     benches,
//     bench_hibkem2_new,
//     bench_hibkem2_setup,
//     bench_hibkem2_extract,
//     bench_hibkem2_delegate,
//     bench_hibkem2_encrypt,
//     bench_hibkem2_decrypt
// );
// criterion_main!(benches);
