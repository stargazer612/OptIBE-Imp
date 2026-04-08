use rand::thread_rng;

use criterion::Criterion;
use std::time::Instant;

use std::hint::black_box as blb;

use ibe_schemes::curve::*;
use ibe_schemes::{HIBEScheme, IBEScheme};

fn rand_string(len: usize) -> String {
    let mut rng = thread_rng();
    let chars = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    (0..len)
        .map(|_| chars[rng.gen_range(0..chars.len())] as char)
        .collect()
}

fn rand_hierarchy(depth: usize, id_len: usize) -> Vec<String> {
    (0..depth).map(|_| rand_string(id_len)).collect()
}

pub fn bench_ibe_scheme_setup<T: IBEScheme>(scheme: T, c: &mut Criterion) {
    let desc = format!("{}_setup", scheme.name());
    let mut rng = thread_rng();
    c.bench_function(&desc, |b| b.iter(|| scheme.setup(&mut rng)));
}

pub fn bench_ibe_scheme_keygen<T: IBEScheme>(scheme: T, id_len: usize, c: &mut Criterion) {
    let mut rng = thread_rng();

    let desc = format!("{}_keygen_{}", scheme.name(), id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (msk, _) = scheme.setup(&mut rng);

            let ids = (0..n).map(|_| rand_string(id_len)).collect::<Vec<_>>();

            let start = Instant::now();
            let res = ids
                .into_iter()
                .map(|id| scheme.keygen(&mut rng, &msk, id))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_ibe_scheme_encrypt<T: IBEScheme>(scheme: T, id_len: usize, c: &mut Criterion) {
    let mut rng = thread_rng();

    let desc = format!("{}_encrypt_{}", scheme.name(), id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (_, mpk) = scheme.setup(&mut rng);

            let ids = (0..n).map(|_| rand_string(id_len)).collect::<Vec<_>>();

            let start = Instant::now();
            let res = ids
                .into_iter()
                .map(|id| scheme.encrypt(&mut rng, &mpk, id))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_ibe_scheme_decrypt<T: IBEScheme>(scheme: T, id_len: usize, c: &mut Criterion) {
    let mut rng = thread_rng();

    let desc = format!("{}_decrypt_{}", scheme.name(), id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (msk, mpk) = scheme.setup(&mut rng);

            let ids = (0..n).map(|_| rand_string(id_len)).collect::<Vec<_>>();
            let usks = ids
                .iter()
                .map(|i| scheme.keygen(&mut rng, &msk, i.clone()))
                .collect::<Vec<_>>();
            let cts = ids
                .iter()
                .map(|i| scheme.encrypt(&mut rng, &mpk, i.clone()))
                .collect::<Vec<_>>();

            let start = Instant::now();
            let res = usks
                .iter()
                .zip(cts)
                .map(|(usk, (ct, _))| scheme.decrypt(&usk, &ct))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_hibe_scheme_setup<T: HIBEScheme>(scheme: T, c: &mut Criterion) {
    let desc = format!("{}_setup", scheme.name());
    let mut rng = thread_rng();
    c.bench_function(&desc, |b| b.iter(|| scheme.setup(&mut rng)));
}

pub fn bench_hibe_scheme_keygen<T: HIBEScheme>(
    scheme: T,
    depth: usize,
    id_len: usize,
    c: &mut Criterion,
) {
    let mut rng = thread_rng();

    let desc = format!("{}_keygen_{}_{}", scheme.name(), depth, id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (msk, _) = scheme.setup(&mut rng);

            let ids = (0..n)
                .map(|_| rand_hierarchy(depth, id_len))
                .collect::<Vec<_>>();

            let start = Instant::now();
            let res = ids
                .into_iter()
                .map(|id| scheme.keygen(&mut rng, &msk, id))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_hibe_scheme_encrypt<T: HIBEScheme>(
    scheme: T,
    depth: usize,
    id_len: usize,
    c: &mut Criterion,
) {
    let mut rng = thread_rng();

    let desc = format!("{}_encrypt_{}_{}", scheme.name(), depth, id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (_, mpk) = scheme.setup(&mut rng);

            let ids = (0..n)
                .map(|_| rand_hierarchy(depth, id_len))
                .collect::<Vec<_>>();

            let start = Instant::now();
            let res = ids
                .into_iter()
                .map(|id| scheme.encrypt(&mut rng, &mpk, id))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_hibe_scheme_decrypt<T: HIBEScheme>(
    scheme: T,
    usk_depth: usize,
    ct_depth: usize,
    id_len: usize,
    c: &mut Criterion,
) {
    assert!(usk_depth <= ct_depth);
    let mut rng = thread_rng();

    let desc = format!(
        "{}_decrypt_{}_{}_{}",
        scheme.name(),
        usk_depth,
        ct_depth,
        id_len
    );
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (msk, mpk) = scheme.setup(&mut rng);

            let ids = (0..n)
                .map(|_| rand_hierarchy(ct_depth, id_len))
                .collect::<Vec<_>>();
            let usks = ids
                .iter()
                .map(|i| scheme.keygen(&mut rng, &msk, i.clone()[..usk_depth].to_vec()))
                .collect::<Vec<_>>();
            let cts = ids
                .iter()
                .map(|i| scheme.encrypt(&mut rng, &mpk, i.clone()))
                .collect::<Vec<_>>();

            let start = Instant::now();
            let res = usks
                .iter()
                .zip(cts)
                .map(|(usk, (ct, _))| scheme.decrypt(&mpk, &usk, &ct))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}

pub fn bench_hibe_scheme_delegate<T: HIBEScheme>(
    scheme: T,
    depth: usize,
    id_len: usize,
    c: &mut Criterion,
) {
    let mut rng = thread_rng();

    let desc = format!("{}_delegate_{}_{}", scheme.name(), depth, id_len);
    c.bench_function(&desc, |b| {
        b.iter_custom(|n| {
            let (msk, mpk) = scheme.setup(&mut rng);

            let ids = (0..n)
                .map(|_| rand_hierarchy(depth, id_len))
                .collect::<Vec<_>>();
            let usks = ids
                .iter()
                .map(|i| scheme.keygen(&mut rng, &msk, i.clone()))
                .collect::<Vec<_>>();
            let extensions = (0..n).map(|_| rand_string(id_len)).collect::<Vec<_>>();

            let start = Instant::now();
            let res = usks
                .iter()
                .zip(extensions)
                .map(|(usk, ext)| scheme.delegate(&mut rng, &mpk, &usk, ext))
                .collect::<Vec<_>>();
            let time = start.elapsed();
            let _ = blb(res);
            time
        })
    });
}
