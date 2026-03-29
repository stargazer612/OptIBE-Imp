// use criterion::{Criterion, criterion_group, criterion_main};

// use std::hint::black_box as bb;

// use rand::thread_rng;
// use ibe_schemes::*;

// pub fn bench_affine_mac_levels2_new(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 128;

//     c.bench_function("affine_mac_levels2_new", |b| {
//         b.iter(|| AffineMacLevels2::new(bb(k), bb(max_levels), bb(identity_len)))
//     });
// }

// pub fn bench_affine_mac_levels2_gen(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 128;

//     let mac = AffineMacLevels2::new(k, max_levels, identity_len);

//     c.bench_function("affine_mac_levels2_gen", |b| b.iter(|| mac.gen_mac()));
// }

// pub fn bench_affine_mac_levels2_tag(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 128;
//     let mac = AffineMacLevels2::new(k, max_levels, identity_len);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//     ];

//     c.bench_function("affine_mac_levels2_tag", |b| {
//         b.iter(|| mac.tag(bb(&sk), bb(&messages)))
//     });
// }

// pub fn bench_affine_mac_levels2_verify(c: &mut Criterion) {
//     let k = 2;
//     let max_levels = 4;
//     let identity_len = 128;
//     let mac = AffineMacLevels2::new(k, max_levels, identity_len);
//     let sk = mac.gen_mac();

//     let messages = vec![
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//         generate_random_message_bits(identity_len),
//     ];

//     let tag = mac.tag(&sk, &messages);

//     c.bench_function("affine_mac_levels2_verify", |b| {
//         b.iter(|| mac.verify(bb(&sk), bb(&messages), bb(&tag)))
//     });
// }

// criterion_group!(
//     benches,
//     bench_affine_mac_levels2_new,
//     bench_affine_mac_levels2_gen,
//     bench_affine_mac_levels2_tag,
//     bench_affine_mac_levels2_verify
// );
// criterion_main!(benches);
