use clap::{Arg, Command, value_parser};
use criterion::Criterion;

use ibe_schemes::standard::hibkem1::HIBKEM1;
use ibe_schemes::standard::ibkem1::IBKEM1;
use ibe_schemes::standard::unbounded_hibe::UnboundedHIBE;

use ibe_schemes::idealized::a_lostw::ALOSTW;
use ibe_schemes::idealized::ac_lwr::ACLWR;
use ibe_schemes::idealized::bb::BB;
use ibe_schemes::idealized::bf::BF;
use ibe_schemes::idealized::gctc::GCTC;
use ibe_schemes::idealized::hiberella::Hiberella;

mod common;
use common::*;

enum BMOpts {
    BB {
        algorithm: String,
        id_len: usize,
    },
    BF {
        algorithm: String,
        id_len: usize,
    },
    ACLWR {
        algorithm: String,
        id_len: usize,
        usk_depth: usize,
        ct_depth: usize,
    },
    ALOSTW {
        algorithm: String,
        id_len: usize,
        usk_depth: usize,
        ct_depth: usize,
    },
    GCTC {
        algorithm: String,
        id_len: usize,
        usk_depth: usize,
        ct_depth: usize,
        l: usize,
    },
    Hiberella {
        algorithm: String,
        id_len: usize,
        usk_depth: usize,
        ct_depth: usize,
        l_k: usize,
        l_c: usize,
    },
    IBKEM1 {
        algorithm: String,
        id_len: usize,
        k: usize,
        gamma: usize,
    },
    HIBKEM1 {
        algorithm: String,
        id_len: usize,
        k: usize,
        usk_depth: usize,
        ct_depth: usize,
        max_depth: usize,
        gamma: usize,
    },
    UnboundedHIBE {
        algorithm: String,
        id_len: usize,
        k: usize,
        usk_depth: usize,
        ct_depth: usize,
        gamma: usize,
    },
}

fn parse_opts() -> BMOpts {
    let cmd = Command::new("Benchmark driver")
	// ignore the relic argument from `cargo bench --bench driver`
        .arg(Arg::new("bench")
             .hide(true)
             .long("bench")
             .num_args(0))

	// the scheme to be benchmarked
        .arg(Arg::new("scheme")
             .long("scheme")
             .required(true)
             .value_parser(["bb", "bf", "aclwr", "a_lostw", "gctc", "hiberella", "ibkem1", "hibkem1", "unbounded_hibe"])
             .help("The name of the scheme to benchmark"))

	// the algorithm to run
        .arg(Arg::new("algorithm")
             .long("algorithm")
             .required(true)
             .value_parser(["setup", "keygen", "encrypt", "decrypt", "delegate"])
             .help("The algorithm to benchmark"))

        // set the identity length (number of characters in string)
        .arg(Arg::new("id_len")
             .long("id_len")
             .default_value("128")
             .value_parser(value_parser!(usize))
             .help("The length (in characters) of a single identity (per hierarchy level for HIBE)"))

	// set the hierarchy depth (of user secret key)
        .arg(Arg::new("usk_depth")
             .long("usk_depth")
             .value_parser(value_parser!(usize))
             .help("The depth of the policy hierarchy user secret key (ignored if scheme = 'bb', 'bf' or 'ibkem1')"))

    // set the hierarchy depth (of ciphertext)
        .arg(Arg::new("ct_depth")
             .long("ct_depth")
             .value_parser(value_parser!(usize))
             .help("The depth of the policy hierarchy in the ciphertext (ignored if scheme = 'bb', 'bf' or 'ibkem1')"))


	// set the maximum hierarchy depth (for bounded schemes)
        .arg(Arg::new("max_depth")
             .long("max_depth")
             .value_parser(value_parser!(usize))
             .help("The maximum hierarchy depth for bounded schemes (ignored unless scheme = 'hibkem1')"))

	// set the GCTC partition size
        .arg(Arg::new("l")
             .long("l")
             .value_parser(value_parser!(usize))
             .help("The partition size of GCTC scheme (ignored unless scheme = 'gctc')"))

	// set the Hiberella key partition size
        .arg(Arg::new("l_k")
             .long("l_k")
             .value_parser(value_parser!(usize))
             .help("The key-partition size of Hiberella scheme (ignored unless scheme = 'hiberella')"))

	// set the Hiberella ciphertext partition size
        .arg(Arg::new("l_c")
             .long("l_c")
             .value_parser(value_parser!(usize))
             .help("The ciphertext-partition size of Hiberella scheme (ignored unless scheme = 'hiberella')"))

	// set the security parameter of the k-LIN assumption
        .arg(Arg::new("k")
             .long("k")
             .value_parser(value_parser!(usize))
             .help("The security parameter k for the k-LIN assumption (ignored unless scheme = 'ibkem1', 'hibkem1' or 'unbounded_hibe')"))

	// the security parameter gamma for IBKEM, HIBKEM1 and UnboundedHIBE
        .arg(Arg::new("gamma")
	     .long("gamma")
	     .value_parser(value_parser!(usize))
	     .help("The security parameter gamma of the standard model schemes (ignored unless scheme = 'ibkem1', 'hibkem1' or 'unbounded_hibe')"));

    let matches = cmd.get_matches();

    let scheme = matches.get_one::<String>("scheme").unwrap().clone();
    let algorithm = matches.get_one::<String>("algorithm").unwrap().clone();
    let id_len = *matches.get_one::<usize>("id_len").unwrap();

    if scheme == "bb" {
        if algorithm == "delegate" {
            panic!("invalid algorithm: delegate");
        }
        return BMOpts::BB { algorithm, id_len };
    } else if scheme == "bf" {
        if algorithm == "delegate" {
            panic!("invalid algorithm: delegate");
        }
        return BMOpts::BF { algorithm, id_len };
    } else if scheme == "aclwr" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        return BMOpts::ACLWR {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
        };
    } else if scheme == "a_lostw" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        return BMOpts::ALOSTW {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
        };
    } else if scheme == "gctc" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        let l = matches
            .get_one::<usize>("l")
            .map(|t| *t)
            .expect("missing option: l");
        return BMOpts::GCTC {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
            l,
        };
    } else if scheme == "hiberella" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        let l_k = matches
            .get_one::<usize>("l_k")
            .map(|t| *t)
            .expect("missing option: l_k");
        let l_c = matches
            .get_one::<usize>("l_c")
            .map(|t| *t)
            .expect("missing option: l_c");
        return BMOpts::Hiberella {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
            l_k,
            l_c,
        };
    } else if scheme == "ibkem1" {
        if algorithm == "delegate" {
            panic!("invalid algorithm: delegate");
        }
        let k = matches
            .get_one::<usize>("k")
            .map(|t| *t)
            .expect("missing option: k");
        let gamma = matches
            .get_one::<usize>("gamma")
            .map(|t| *t)
            .expect("missing option: gamma");
        if k < 1 || k > 2 {
            panic!("invalid k: {}", k);
        }
        return BMOpts::IBKEM1 {
            algorithm,
            id_len,
            k,
            gamma,
        };
    } else if scheme == "hibkem1" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        let max_depth = matches
            .get_one::<usize>("max_depth")
            .map(|t| *t)
            .expect("missing option: max_depth");
        let k = matches
            .get_one::<usize>("k")
            .map(|t| *t)
            .expect("missing option: k");
        let gamma = matches
            .get_one::<usize>("gamma")
            .map(|t| *t)
            .expect("missing option: gamma");
        if k < 1 || k > 2 {
            panic!("invalid k: {}", k);
        }
        return BMOpts::HIBKEM1 {
            algorithm,
            id_len,
            k,
            usk_depth,
            ct_depth,
            max_depth,
            gamma,
        };
    } else if scheme == "unbounded_hibe" {
        let usk_depth = matches
            .get_one::<usize>("usk_depth")
            .map(|t| *t)
            .expect("missing option: usk_depth");
        let ct_depth = matches
            .get_one::<usize>("ct_depth")
            .map(|t| *t)
            .expect("missing option: ct_depth");
        let gamma = matches
            .get_one::<usize>("gamma")
            .map(|t| *t)
            .expect("missing option: gamma");
        let k = matches
            .get_one::<usize>("k")
            .map(|t| *t)
            .expect("missing option: k");
        if k < 1 || k > 2 {
            panic!("invalid k: {}", k);
        }
        return BMOpts::UnboundedHIBE {
            algorithm,
            id_len,
            k,
            usk_depth,
            ct_depth,
            gamma,
        };
    } else {
        unreachable!();
    }
}

fn bench_bb_scheme(algorithm: String, id_len: usize) {
    let mut c = Criterion::default();
    let scheme = BB::new();
    match algorithm.as_str() {
        "setup" => bench_ibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_ibe_scheme_keygen(scheme, id_len, &mut c),
        "encrypt" => bench_ibe_scheme_encrypt(scheme, id_len, &mut c),
        "decrypt" => bench_ibe_scheme_decrypt(scheme, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_bf_scheme(algorithm: String, id_len: usize) {
    let mut c = Criterion::default();
    let scheme = BF::new();
    match algorithm.as_str() {
        "setup" => bench_ibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_ibe_scheme_keygen(scheme, id_len, &mut c),
        "encrypt" => bench_ibe_scheme_encrypt(scheme, id_len, &mut c),
        "decrypt" => bench_ibe_scheme_decrypt(scheme, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bew_aclwr_scheme(algorithm: String, id_len: usize, usk_depth: usize, ct_depth: usize) {
    let mut c = Criterion::default();
    let scheme = ACLWR::new();
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_alostw_scheme(algorithm: String, id_len: usize, usk_depth: usize, ct_depth: usize) {
    let mut c = Criterion::default();
    let scheme = ALOSTW::new();
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_gctc_scheme(
    algorithm: String,
    id_len: usize,
    usk_depth: usize,
    ct_depth: usize,
    l: usize,
) {
    let mut c = Criterion::default();
    let scheme = GCTC::new(l);
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_hiberella_scheme(
    algorithm: String,
    id_len: usize,
    usk_depth: usize,
    ct_depth: usize,
    l_k: usize,
    l_c: usize,
) {
    let mut c = Criterion::default();
    let scheme = Hiberella::new(l_k, l_c);
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_ibkem1_scheme(algorithm: String, id_len: usize, k: usize, gamma: usize) {
    let mut c = Criterion::default();
    let scheme = IBKEM1::new(k, gamma);
    match algorithm.as_str() {
        "setup" => bench_ibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_ibe_scheme_keygen(scheme, id_len, &mut c),
        "encrypt" => bench_ibe_scheme_encrypt(scheme, id_len, &mut c),
        "decrypt" => bench_ibe_scheme_decrypt(scheme, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_hibkem1_scheme(
    algorithm: String,
    id_len: usize,
    k: usize,
    max_depth: usize,
    usk_depth: usize,
    ct_depth: usize,
    gamma: usize,
) {
    let mut c = Criterion::default();
    let scheme = HIBKEM1::new(k, max_depth, gamma);
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn bench_unbounded_hibe_scheme(
    algorithm: String,
    id_len: usize,
    k: usize,
    usk_depth: usize,
    ct_depth: usize,
    gamma: usize,
) {
    let mut c = Criterion::default();
    let scheme = UnboundedHIBE::new(k, gamma);
    match algorithm.as_str() {
        "setup" => bench_hibe_scheme_setup(scheme, &mut c),
        "keygen" => bench_hibe_scheme_keygen(scheme, usk_depth, id_len, &mut c),
        "encrypt" => bench_hibe_scheme_encrypt(scheme, ct_depth, id_len, &mut c),
        "decrypt" => bench_hibe_scheme_decrypt(scheme, usk_depth, ct_depth, id_len, &mut c),
        "delegate" => bench_hibe_scheme_delegate(scheme, usk_depth, id_len, &mut c),
        _ => unreachable!(),
    }
}

fn main() {
    let opts = parse_opts();
    match opts {
        BMOpts::BB { algorithm, id_len } => bench_bb_scheme(algorithm, id_len),
        BMOpts::BF { algorithm, id_len } => bench_bf_scheme(algorithm, id_len),
        BMOpts::ACLWR {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
        } => bew_aclwr_scheme(algorithm, id_len, usk_depth, ct_depth),
        BMOpts::ALOSTW {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
        } => bench_alostw_scheme(algorithm, id_len, usk_depth, ct_depth),
        BMOpts::GCTC {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
            l,
        } => bench_gctc_scheme(algorithm, id_len, usk_depth, ct_depth, l),
        BMOpts::Hiberella {
            algorithm,
            id_len,
            usk_depth,
            ct_depth,
            l_k,
            l_c,
        } => bench_hiberella_scheme(algorithm, id_len, usk_depth, ct_depth, l_k, l_c),
        BMOpts::IBKEM1 {
            algorithm,
            id_len,
            k,
            gamma,
        } => bench_ibkem1_scheme(algorithm, id_len, k, gamma),
        BMOpts::HIBKEM1 {
            algorithm,
            id_len,
            k,
            usk_depth,
            ct_depth,
            max_depth,
            gamma,
        } => bench_hibkem1_scheme(algorithm, id_len, k, max_depth, usk_depth, ct_depth, gamma),
        BMOpts::UnboundedHIBE {
            algorithm,
            id_len,
            k,
            usk_depth,
            ct_depth,
            gamma,
        } => bench_unbounded_hibe_scheme(algorithm, id_len, k, usk_depth, ct_depth, gamma),
    }
}
