// use criterion::{Criterion, criterion_group, criterion_main};

// use std::hint::black_box as bb;

// use rand::thread_rng;
// use ibe_schemes::*;

// pub fn bench_unbounded_hibe_new(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;

//     c.bench_function("unbounded_hibe_new", |b| {
//         b.iter(|| UnboundedHIBE::new(bb(k), bb(gamma)))
//     });
// }

// pub fn bench_unbounded_hibe_setup(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);

//     c.bench_function("unbounded_hibe_setup", |b| b.iter(|| hibe.setup()));
// }

// pub fn bench_unbounded_hibe_extract_depth1(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (_pk, _dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let id_l1 = id[0..1].to_vec();

//     c.bench_function("unbounded_hibe_extract_depth1", |b| {
//         b.iter(|| hibe.extract(bb(&sk), bb(&id_l1)))
//     });
// }

// pub fn bench_unbounded_hibe_extract_depth4(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (_pk, _dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     c.bench_function("unbounded_hibe_extract_depth4", |b| {
//         b.iter(|| hibe.extract(bb(&sk), bb(&id)))
//     });
// }

// pub fn bench_unbounded_hibe_delegate(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (_pk, dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let id_l3 = id[0..3].to_vec();
//     let usk = hibe.extract(&sk, &id_l3);

//     c.bench_function("unbounded_hibe_delegate", |b| {
//         b.iter(|| hibe.delegate(bb(&dk), bb(&usk), bb(&id_l3), bb(id[3].clone())))
//     });
// }

// pub fn bench_unbounded_hibe_rerand(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (_pk, dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let usk = hibe.extract(&sk, &id);

//     c.bench_function("unbounded_hibe_rerand", |b| {
//         b.iter(|| hibe.rerand_usk(bb(&dk), bb(&id), bb(&usk)))
//     });
// }

// pub fn bench_unbounded_hibe_encrypt_depth1(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (pk, _dk, _sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let id_l1 = id[0..1].to_vec();

//     c.bench_function("unbounded_hibe_encrypt_depth1", |b| {
//         b.iter(|| hibe.encrypt(bb(&pk), bb(&id_l1)))
//     });
// }

// pub fn bench_unbounded_hibe_encrypt_depth4(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (pk, _dk, _sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     c.bench_function("unbounded_hibe_encrypt_depth4", |b| {
//         b.iter(|| hibe.encrypt(bb(&pk), bb(&id)))
//     });
// }

// pub fn bench_unbounded_hibe_decrypt_depth1(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (pk, _dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let id_l1 = id[0..1].to_vec();
//     let usk = hibe.extract(&sk, &id_l1);
//     let (_, ct) = hibe.encrypt(&pk, &id_l1);

//     c.bench_function("unbounded_hibe_decrypt_depth1", |b| {
//         b.iter(|| hibe.decrypt(bb(&usk), bb(&ct)))
//     });
// }

// pub fn bench_unbounded_hibe_decrypt_depth4(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let hibe = UnboundedHIBE::new(k, gamma);
//     let (pk, _dk, sk) = hibe.setup();
//     let (_, id) = generate_hierarchical_identity(4, gamma);

//     let usk = hibe.extract(&sk, &id);
//     let (_, ct) = hibe.encrypt(&pk, &id);

//     c.bench_function("unbounded_hibe_decrypt_depth4", |b| {
//         b.iter(|| hibe.decrypt(bb(&usk), bb(&ct)))
//     });
// }

// criterion_group!(
//     benches,
//     bench_unbounded_hibe_new,
//     bench_unbounded_hibe_setup,
//     bench_unbounded_hibe_extract_depth1,
//     bench_unbounded_hibe_extract_depth4,
//     bench_unbounded_hibe_delegate,
//     bench_unbounded_hibe_rerand,
//     bench_unbounded_hibe_encrypt_depth1,
//     bench_unbounded_hibe_encrypt_depth4,
//     bench_unbounded_hibe_decrypt_depth1,
//     bench_unbounded_hibe_decrypt_depth4,
// );
// criterion_main!(benches);
