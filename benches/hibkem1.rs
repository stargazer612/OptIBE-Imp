// use criterion::{Criterion, criterion_group, criterion_main};

// use std::hint::black_box as bb;

// use rand::thread_rng;
// use ibe_schemes::*;

// pub fn bench_hibkem1_new(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;

//     c.bench_function("hibkem1_new", |b| {
//         b.iter(|| HIBKEM1::new(bb(k), bb(max_levels), bb(identity_len)))
//     });
// }

// pub fn bench_hibkem1_setup(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM1::new(k, max_levels, identity_len);

//     c.bench_function("hibkem1_setup", |b| b.iter(|| hibkem.setup()));
// }

// pub fn bench_hibkem1_extract(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM1::new(k, max_levels, identity_len);
//     let (_pk, _dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     c.bench_function("hibkem1_extract", |b| {
//         b.iter(|| hibkem.extract(bb(&sk), bb(&id)))
//     });
// }

// pub fn bench_hibkem1_delegate(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM1::new(k, max_levels, identity_len);
//     let (_pk, dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     let id_l3 = id[0..3].to_vec();
//     let (usk, udk) = hibkem.extract(&sk, &id_l3);

//     c.bench_function("hibkem1_delegate", |b| {
//         b.iter(|| hibkem.delegate(bb(&dk), bb(&usk), bb(&udk), bb(&id_l3), bb(id[3].clone())))
//     });
// }

// pub fn bench_hibkem1_encrypt(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM1::new(k, max_levels, identity_len);
//     let (pk, _dk, _sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     c.bench_function("hibkem1_encrypt", |b| {
//         b.iter(|| hibkem.encrypt(bb(&pk), bb(&id)))
//     });
// }

// pub fn bench_hibkem1_decrypt(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 32;
//     let hibkem = HIBKEM1::new(k, max_levels, identity_len);
//     let (pk, _dk, sk) = hibkem.setup();
//     let (_, id) = generate_hierarchical_identity(max_levels, identity_len);

//     let (usk, _udk) = hibkem.extract(&sk, &id);
//     let (_, ct) = hibkem.encrypt(&pk, &id);
//     c.bench_function("hibkem1_decrypt", |b| {
//         b.iter(|| hibkem.decrypt(bb(&usk), bb(&ct)))
//     });
// }

// criterion_group!(
//     benches,
//     bench_hibkem1_new,
//     bench_hibkem1_setup,
//     bench_hibkem1_extract,
//     bench_hibkem1_delegate,
//     bench_hibkem1_encrypt,
//     bench_hibkem1_decrypt
// );
// criterion_main!(benches);
