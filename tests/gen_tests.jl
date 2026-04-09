import Random

divs(n) = [d for d = 1:n if n % d == 0]

depths(n) = filter(
    d -> 0 < d <= n,
    sort(unique([1, 2, n ÷ 4, n ÷ 2, (3 * n) ÷ 4, n - 2, n - 1, n])),
)

const STRING_LEN = 2

function gen_hierarchy(d_k, d_c, n = STRING_LEN)
    @assert d_k <= d_c
    ct_ids = [gen_id(n) for _ = 1:d_c]
    usk_ids = ct_ids[1:d_k]
    exts = ct_ids[d_k+1:end]
    join(usk_ids, '.'), join(ct_ids, '.'), exts
end

gen_id(n = STRING_LEN) = Random.randstring(n)


abstract type TestCase end

struct BBDecryptOkTest <: TestCase
    usk_id::String
    ct_id::String
end

struct BFDecryptOkTest <: TestCase
    usk_id::String
    ct_id::String
end

struct ACLWRDecryptOkTest <: TestCase
    usk_id::String
    ct_id::String
end

struct ACLWRDelegateOkTest <: TestCase
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

struct ALOSTWDecryptOkTest <: TestCase
    usk_id::String
    ct_id::String
end

struct ALOSTWDelegateOkTest <: TestCase
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

struct GCTCDecryptOkTest <: TestCase
    l::Int
    usk_id::String
    ct_id::String
end

struct GCTCDelegateOkTest <: TestCase
    l::Int
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

struct HiberellaDecryptOkTest <: TestCase
    l_k::Int
    l_c::Int
    usk_id::String
    ct_id::String
end

struct HiberellaDelegateOkTest <: TestCase
    l_k::Int
    l_c::Int
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

struct IBKEM1DecryptOkTest <: TestCase
    k::Int
    gamma::Int
    usk_id::String
    ct_id::String
end

struct HIBKEM1DecryptOkTest <: TestCase
    k::Int
    gamma::Int
    max_depth::Int
    usk_id::String
    ct_id::String
end

struct HIBKEM1DelegateOkTest <: TestCase
    k::Int
    gamma::Int
    max_depth::Int
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

struct UnboundedHIBEDecryptOkTest <: TestCase
    k::Int
    gamma::Int
    usk_id::String
    ct_id::String
end

struct UnboundedHIBEDelegateOkTest <: TestCase
    k::Int
    gamma::Int
    usk_id::String
    ct_id::String
    exts::Vector{String}
end

function gen_code(tc::BBDecryptOkTest, id::Int)
    """
    #[test]
    fn bb_auto_gen_test_$(id)() {
       let scheme = BB::new();
       test_ibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::BFDecryptOkTest, id::Int)
    """
    #[test]
    fn bf_auto_gen_test_$(id)() {
       let scheme = BF::new();
       test_ibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::ACLWRDecryptOkTest, id::Int)
    """
    #[test]
    fn aclwr_auto_gen_test_$(id)() {
       let scheme = ACLWR::new();
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::ACLWRDelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn ac_lwr_auto_gen_test_$(id)() {
        let scheme = ACLWR::new();
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function gen_code(tc::ALOSTWDecryptOkTest, id::Int)
    """
    #[test]
    fn alost_w_auto_gen_test_$(id)() {
       let scheme = ALOSTW::new();
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::ALOSTWDelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn alost_w_auto_gen_test_$(id)() {
        let scheme = ALOSTW::new();
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function gen_code(tc::GCTCDecryptOkTest, id::Int)
    """
    #[test]
    fn gctc_auto_gen_test_$(id)() {
       const PARTITION_SIZE: usize = $(tc.l);
       let scheme = GCTC::new(PARTITION_SIZE);
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::GCTCDelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn gctc_auto_gen_test_$(id)() {
        const PARTITION_SIZE: usize = $(tc.l);
        let scheme = GCTC::new(PARTITION_SIZE);
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function gen_code(tc::HiberellaDecryptOkTest, id::Int)
    """
    #[test]
    fn hiberella_auto_gen_test_$(id)() {
       const KEY_PARTITION_SIZE: usize = $(tc.l_k);
       const CT_PARTITION_SIZE: usize = $(tc.l_c);
       let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::HiberellaDelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn hiberella_auto_gen_test_$(id)() {
        const KEY_PARTITION_SIZE: usize = $(tc.l_k);
        const CT_PARTITION_SIZE: usize = $(tc.l_c);
        let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function gen_code(tc::IBKEM1DecryptOkTest, id::Int)
    """
    #[test]
    fn ibkem1_auto_gen_test_$(id)() {
       let k = $(tc.k);
       let gamma = $(tc.gamma);
       let scheme = IBKEM1::new(k, gamma);
       test_ibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::HIBKEM1DecryptOkTest, id::Int)
    """
    #[test]
    fn hibkem1_auto_gen_test_$(id)() {
       let k = $(tc.k);
       let max_levels = $(tc.max_depth);
       let gamma = $(tc.gamma);
       let scheme = HIBKEM1::new(k, max_levels, gamma);
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::HIBKEM1DelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn hibkem1_auto_gen_test_$(id)() {
        let k = $(tc.k);
        let max_levels = $(tc.max_depth);
        let gamma = $(tc.gamma);
        let scheme = HIBKEM1::new(k, max_levels, gamma);
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function gen_code(tc::UnboundedHIBEDecryptOkTest, id::Int)
    """
    #[test]
    fn unbounded_hibe_auto_gen_test_$(id)() {
       let k = $(tc.k);
       let gamma = $(tc.gamma);
       let scheme = UnboundedHIBE::new(k, gamma);
       test_hibe_decrypt_ok(scheme, "$(tc.usk_id)", "$(tc.ct_id)");
    }
    """
end

function gen_code(tc::UnboundedHIBEDelegateOkTest, id::Int)
    exts = map(tc.exts) do s
        "String::from(\"$s\")"
    end
    """
    #[test]
    fn unbounded_hibe_auto_gen_test_$(id)() {
        let k = $(tc.k);
        let gamma = $(tc.gamma);
        let scheme = UnboundedHIBE::new(k, gamma);
        test_hibe_multi_delegate_ok(
             scheme,
             "$(tc.usk_id)",
             "$(tc.ct_id)",
             vec![$(join(exts, ", "))],
        );
    }
    """
end

function generate_bb_tests()
    usk_id = gen_id()
    ct_id = usk_id
    [BBDecryptOkTest(usk_id, ct_id)]
end

function generate_bf_tests()
    usk_id = gen_id()
    ct_id = usk_id
    [BFDecryptOkTest(usk_id, ct_id)]
end

function generate_aclwr_tests()
    tcs = []
    for d_c in [1, 2, 5, 10, 50, 100]
        for d_k in depths(d_c)
            usk_id, ct_id, _ = gen_hierarchy(d_k, d_c)
            tc = ACLWRDecryptOkTest(usk_id, ct_id)
            push!(tcs, tc)
        end
    end

    for d_c in [1, 2, 5, 10, 50, 100]
        for d_k in [d for d in depths(d_c) if d != d_c]
            usk_id, ct_id, exts = gen_hierarchy(d_k, d_c)
            tc = ACLWRDelegateOkTest(usk_id, ct_id, exts)
            push!(tcs, tc)
        end
    end
    tcs
end

function generate_alostw_tests()
    tcs = []
    for d_c in [1, 2, 5, 10, 50, 100]
        for d_k in depths(d_c)
            usk_id, ct_id, _ = gen_hierarchy(d_k, d_c)
            tc = ALOSTWDecryptOkTest(usk_id, ct_id)
            push!(tcs, tc)
        end
    end

    for d_c in [1, 2, 5, 10, 50, 100]
        for d_k in [d for d in depths(d_c) if d != d_c]
            usk_id, ct_id, exts = gen_hierarchy(d_k, d_c)
            tc = ALOSTWDelegateOkTest(usk_id, ct_id, exts)
            push!(tcs, tc)
        end
    end
    tcs
end

function generate_gctc_tests()
    tcs = []
    for l in [1, 2, 5, 10, 50, 100]
        for d_c in [1, 2, 5, 10, 50, 100]
            for d_k in depths(d_c)
                usk_id, ct_id, _ = gen_hierarchy(d_k, d_c)
                tc = GCTCDecryptOkTest(l, usk_id, ct_id)
                push!(tcs, tc)
            end
        end
    end

    for l in [1, 2, 5, 10, 50, 100]
        for d_c in [1, 2, 5, 10, 50, 100]
            for d_k in [d for d in depths(d_c) if d != d_c]
                usk_id, ct_id, exts = gen_hierarchy(d_k, d_c)
                tc = GCTCDelegateOkTest(l, usk_id, ct_id, exts)
                push!(tcs, tc)
            end
        end
    end
    tcs
end

function generate_hiberella_tests()
    tcs = []
    # We pick l_k = 6, because 6 = 2*3 is smallest number with non-trivial, different
    # divisors. Since 4 = 2*2 and 2 = 4/2, wrong code using `2` when it should
    # use `4/2` would pass tests.
    l_k = 6

    # We pick n_c_max = 15 > 2*6, because we want at least 2 filled primary partitions of
    # size l_k = 6 and then also some partially/fully filled secondary partitions
    n_c_max = 15
    for l_c in divs(l_k)
        for n_c = 1:n_c_max
            for n_k = 1:n_c
                usk_id, ct_id, _ = gen_hierarchy(n_k, n_c)
                tc = HiberellaDecryptOkTest(l_k, l_c, usk_id, ct_id)
                push!(tcs, tc)
            end
        end
    end

    for l_c in divs(l_k)
        for n_c = 1:n_c_max
            for n_k = 1:n_c-1
                usk_id, ct_id, exts = gen_hierarchy(n_k, n_c)
                tc = HiberellaDelegateOkTest(l_k, l_c, usk_id, ct_id, exts)
                push!(tcs, tc)
            end
        end
    end

    tcs
end

function generate_ibkem1_tests()
    tcs = []
    for k = 1:2
        for gamma in [1, 4, 128, 256]
            usk_id = gen_id()
            ct_id = usk_id
            tc = IBKEM1DecryptOkTest(k, gamma, usk_id, ct_id)
            push!(tcs, tc)
        end
    end
    tcs
end

function generate_hibkem1_tests()
    tcs = []
    for k = 1:2
        for gamma in [1, 4, 128, 256]
            for max_depth in [1, 2, 4, 8, 10, 50, 100]
                for d in depths(max_depth)
                    usk_id, ct_id, _ = gen_hierarchy(d, d)
                    tc = HIBKEM1DecryptOkTest(k, gamma, max_depth, usk_id, ct_id)
                    push!(tcs, tc)
                end
            end
        end
    end

    for k = 1:2
        for gamma in [1, 4, 128, 256]
            for max_depth in [1, 2, 4, 8, 10, 50, 100]
                for d in [d for d in depths(max_depth) if d != max_depth]
                    usk_id, ct_id, exts = gen_hierarchy(d, d)
                    tc = HIBKEM1DelegateOkTest(k, gamma, max_depth, usk_id, ct_id, exts)
                    push!(tcs, tc)
                end
            end
        end
    end
    tcs
end

function generate_unbounded_hibe_tests()
    tcs = []
    for k = 1:2
        for gamma in [1, 4, 128, 256]
            for d_c in [1, 2, 5, 10, 50, 100]
                for d_k in depths(d_c)
                    usk_id, ct_id, _ = gen_hierarchy(d_k, d_c)
                    tc = UnboundedHIBEDecryptOkTest(k, gamma, usk_id, ct_id)
                    push!(tcs, tc)
                end
            end
        end
    end

    for k = 1:2
        for gamma in [1, 4, 128, 256]
            for d_c in [1, 2, 5, 10, 50, 100]
                for d_k in [d for d in depths(d_c) if d != d_c]
                    usk_id, ct_id, exts = gen_hierarchy(d_k, d_c)
                    tc = UnboundedHIBEDelegateOkTest(k, gamma, usk_id, ct_id, exts)
                    push!(tcs, tc)
                end
            end
        end
    end
    tcs
end

function write_tests(file, header, tcs)
    println(file, header)
    for (id, tc) in enumerate(tcs)
        println(file, gen_code(tc, id))
    end
end

function write_bb_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::bb::BB;
    """
    tcs = generate_bb_tests()
    open("./bb_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_bf_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::bf::BF;
    """
    tcs = generate_bf_tests()
    open("./bf_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_aclwr_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::ac_lwr::ACLWR;
    """
    tcs = generate_aclwr_tests()
    open("./ac_lwr_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_alostw_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::a_lostw::ALOSTW;
    """
    tcs = generate_alostw_tests()
    open("./a_lostw_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_gctc_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::gctc::GCTC;
    """
    tcs = generate_gctc_tests()
    open("./gctc_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_hiberella_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::idealized::hiberella::Hiberella;
    """
    tcs = generate_hiberella_tests()
    open("./hiberella_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_ibkem1_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::standard::ibkem1::IBKEM1;
    """
    tcs = generate_ibkem1_tests()
    open("./ibkem1_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_hibkem1_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::standard::hibkem1::HIBKEM1;
    """
    tcs = generate_hibkem1_tests()
    open("./hibkem1_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function write_unbounded_hibe_tests()
    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::standard::unbounded_hibe::UnboundedHIBE;
    """
    tcs = generate_unbounded_hibe_tests()
    open("./unbounded_hibe_auto_gen.rs", "w+") do f
        write_tests(f, header, tcs)
    end
end

function main()
    Random.seed!(1234)
    write_bb_tests()
    write_bf_tests()
    write_aclwr_tests()
    write_alostw_tests()
    write_gctc_tests()
    write_hiberella_tests()
    write_ibkem1_tests()
    write_hibkem1_tests()
    write_unbounded_hibe_tests()
end

main()
