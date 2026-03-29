// use criterion::{Criterion, criterion_group, criterion_main};

// use std::hint::black_box as bb;

// use rand::thread_rng;
// use ibe_schemes::*;

// pub fn bench_unbounded_affine_mac_new(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;

//     c.bench_function("unbounded_affine_mac_new", |b| {
//         b.iter(|| UnboundedAffineMAC::new(bb(k), bb(gamma)))
//     });
// }

// pub fn bench_unbounded_affine_mac_gen(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;

//     let mac = UnboundedAffineMAC::new(k, gamma);

//     c.bench_function("unbounded_affine_mac_gen", |b| b.iter(|| mac.gen_mac()));
// }

// pub fn bench_unbounded_affine_mac_tag_depth1(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![generate_random_message_bits(gamma)];

//     c.bench_function("unbounded_affine_mac_tag_depth1", |b| {
//         b.iter(|| mac.tag(bb(&sk), bb(&messages)))
//     });
// }

// pub fn bench_unbounded_affine_mac_tag_depth2(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//     ];

//     c.bench_function("unbounded_affine_mac_tag_depth2", |b| {
//         b.iter(|| mac.tag(bb(&sk), bb(&messages)))
//     });
// }

// pub fn bench_unbounded_affine_mac_tag_depth4(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//     ];

//     c.bench_function("unbounded_affine_mac_tag_depth4", |b| {
//         b.iter(|| mac.tag(bb(&sk), bb(&messages)))
//     });
// }

// pub fn bench_unbounded_affine_mac_verify_depth1(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![generate_random_message_bits(gamma)];
//     let tag = mac.tag(&sk, &messages);

//     c.bench_function("unbounded_affine_mac_verify_depth1", |b| {
//         b.iter(|| mac.verify(bb(&sk), bb(&messages), bb(&tag)))
//     });
// }

// pub fn bench_unbounded_affine_mac_verify_depth2(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//     ];
//     let tag = mac.tag(&sk, &messages);

//     c.bench_function("unbounded_affine_mac_verify_depth2", |b| {
//         b.iter(|| mac.verify(bb(&sk), bb(&messages), bb(&tag)))
//     });
// }

// pub fn bench_unbounded_affine_mac_verify_depth4(c: &mut Criterion) {
//     let k = 2;
//     let gamma = 128;
//     let mac = UnboundedAffineMAC::new(k, gamma);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//         generate_random_message_bits(gamma),
//     ];
//     let tag = mac.tag(&sk, &messages);

//     c.bench_function("unbounded_affine_mac_verify_depth4", |b| {
//         b.iter(|| mac.verify(bb(&sk), bb(&messages), bb(&tag)))
//     });
// }

// criterion_group!(
//     benches,
//     bench_unbounded_affine_mac_new,
//     bench_unbounded_affine_mac_gen,
//     bench_unbounded_affine_mac_tag_depth1,
//     bench_unbounded_affine_mac_tag_depth2,
//     bench_unbounded_affine_mac_tag_depth4,
//     bench_unbounded_affine_mac_verify_depth1,
//     bench_unbounded_affine_mac_verify_depth2,
//     bench_unbounded_affine_mac_verify_depth4,
// );
// criterion_main!(benches);
