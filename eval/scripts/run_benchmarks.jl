import Dates: now, Millisecond, datetime2unix
import DataFrames as DF
import CSV

abstract type BMOpts end

struct BB <: BMOpts
    algorithm::AbstractString
    id_len::Int
end

struct BF <: BMOpts
    algorithm::AbstractString
    id_len::Int
end

struct ACLWR <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
end

struct ALOSTW <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
end

struct GCTC <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
    l::Int
end

struct Hiberella <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
    l_k::Int
    l_c::Int
end

struct IBKEM1 <: BMOpts
    algorithm::AbstractString
    id_len::Int
    k::Int
    gamma::Int
end

struct HIBKEM1 <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
    max_depth::Int
    k::Int
    gamma::Int
end

struct UnboundedHIBE <: BMOpts
    algorithm::AbstractString
    id_len::Int
    usk_depth::Int
    ct_depth::Int
    k::Int
    gamma::Int
end

const IBE_ALGORITHMS = ["setup", "keygen", "encrypt", "decrypt"]
const HIBE_ALGORITHMS = ["setup", "keygen", "encrypt", "decrypt", "delegate"]
const HIERARCHY_DEPTHS = vcat(1:10, 20:10:100, 15:50:250)
const ID_LEN = 10
const GAMMA = 256
const D_LIN_K = [1, 2]

_divs(n) = [d for d = 1:n if iszero(n % d)]

derive_usk_depths(d) = sort(
    filter(
        x -> x > 0 && x <= d,
        unique(vcat(1, 2, 3, cld(d, 4), cld(d, 2), 3 * cld(d, 4), d - 2, d - 1, d)),
    ),
)

function generate_bb_params()
    res = []
    for alg in IBE_ALGORITHMS
        push!(res, BB(alg, ID_LEN))
    end
    res
end

function generate_bf_params()
    res = []
    for alg in IBE_ALGORITHMS
        push!(res, BF(alg, ID_LEN))
    end
    res
end

function generate_aclwr_params()
    res = []
    # setup is independent of usk_depth and ct_depth
    push!(res, ACLWR("setup", ID_LEN, 0, 0))
    # keygen is independent of ct_depth
    for d in HIERARCHY_DEPTHS
        push!(res, ACLWR("keygen", ID_LEN, d, 0))
    end
    # encrypt is independent of usk_depth
    for d in HIERARCHY_DEPTHS
        push!(res, ACLWR("encrypt", ID_LEN, 0, d))
    end
    # decrypt depends on combinations of usk_depth and ct_depth
    for ct_depth in HIERARCHY_DEPTHS
        for usk_depth in derive_usk_depths(ct_depth)
            push!(res, ACLWR("decrypt", ID_LEN, usk_depth, ct_depth))
        end
    end
    res
end

function generate_alost_params()
    res = []
    # setup is independent of usk_depth and ct_depth
    push!(res, ALOSTW("setup", ID_LEN, 0, 0))
    # keygen is independent of ct_depth
    for d in HIERARCHY_DEPTHS
        push!(res, ALOSTW("keygen", ID_LEN, d, 0))
    end
    # encrypt is independent of usk_depth
    for d in HIERARCHY_DEPTHS
        push!(res, ALOSTW("encrypt", ID_LEN, 0, d))
    end
    # decrypt depends on combinations of usk_depth and ct_depth
    for ct_depth in HIERARCHY_DEPTHS
        for usk_depth in derive_usk_depths(ct_depth)
            push!(res, ALOSTW("decrypt", ID_LEN, usk_depth, ct_depth))
        end
    end
    res
end

function generate_gctc_params()
    res = []
    # setup is independent of usk_depth and ct_depth
    push!(res, GCTC("setup", ID_LEN, 0, 0, 0))

    # everything except setup depends on l
    for l in [1, 2, 5, 10, 20, 50, 100]
        # keygen is independent of ct_depth
        for d in HIERARCHY_DEPTHS
            push!(res, GCTC("keygen", ID_LEN, d, 0, l))
        end
        # encrypt is independent of usk_depth
        for d in HIERARCHY_DEPTHS
            push!(res, GCTC("encrypt", ID_LEN, 0, d, l))
        end
        # decrypt depends on combinations of usk_depth and ct_depth
        for ct_depth in HIERARCHY_DEPTHS
            for usk_depth in derive_usk_depths(ct_depth)
                push!(res, GCTC("decrypt", ID_LEN, usk_depth, ct_depth, l))
            end
        end
    end
    res
end

function generate_hiberella_params()
    res = []
    # setup is independent of usk_depth, ct_depth, l_k and l_c
    push!(res, Hiberella("setup", ID_LEN, 0, 0, 1, 1))

    # everyting except setup depends on l_k, l_c or both
    for l_k in [1, 2, 5, 10, 20, 50, 100]
        for l_c in [1, l_k]
            # keygen is independent of ct_depth
            for d in HIERARCHY_DEPTHS
                push!(res, Hiberella("keygen", ID_LEN, d, 0, l_k, l_c))
            end
            # encrypt is independent of usk_depth
            for d in HIERARCHY_DEPTHS
                push!(res, Hiberella("encrypt", ID_LEN, 0, d, l_k, l_c))
            end
            # decrypt depends on combinations of usk_depth and ct_depth
            for ct_depth in HIERARCHY_DEPTHS
                for usk_depth in derive_usk_depths(ct_depth)
                    push!(res, Hiberella("decrypt", ID_LEN, usk_depth, ct_depth, l_k, l_c))
                end
            end
        end
    end
    res
end

function generate_ibkem1_params()
    res = []
    for alg in IBE_ALGORITHMS
        for k in D_LIN_K
            push!(res, IBKEM1(alg, ID_LEN, k, GAMMA))
        end
    end
    res
end

function generate_hibkem1_params()
    # Rust implementation is not optimized yet
    []
end

function generate_unbounded_hibe_params()
    res = []
    # setup is independent of usk_depth and ct_depth
    for k in D_LIN_K
        push!(res, UnboundedHIBE("setup", ID_LEN, 0, 0, k, GAMMA))
    end
    # keygen is independent of ct_depth
    for d in HIERARCHY_DEPTHS
        for k in D_LIN_K
            push!(res, UnboundedHIBE("keygen", ID_LEN, d, 0, k, GAMMA))
        end
    end
    # encrypt is independent of usk_depth
    for d in HIERARCHY_DEPTHS
        for k in D_LIN_K
            push!(res, UnboundedHIBE("keygen", ID_LEN, 0, d, k, GAMMA))
        end
    end
    # decrypt depends on combinations of usk_depth and ct_depth
    for ct_depth in HIERARCHY_DEPTHS
        for usk_depth in derive_usk_depths(ct_depth)
            for k in D_LIN_K
                push!(res, UnboundedHIBE("decrypt", ID_LEN, usk_depth, ct_depth, k, GAMMA))
            end
        end
    end
    res
end

function generate_all_params()
    vcat(
        # generate_bb_params(),
        # generate_bf_params(),
        generate_aclwr_params(),
        generate_alost_params(),
        generate_gctc_params(),
        generate_hiberella_params(),
        # generate_ibkem1_params(),
        # Rust implementation is not yet optimized
        # generate_hibkem1_params(),
        # generate_unbounded_hibe_params(),
    )
end

function build_cmd(p::BB)
    `cargo bench --bench driver -- --scheme bb --algorithm $(p.algorithm) --id_len $(p.id_len)`
end

function build_cmd(p::BF)
    `cargo bench --bench driver -- --scheme bf --algorithm $(p.algorithm) --id_len $(p.id_len)`
end

function build_cmd(p::ACLWR)
    `cargo bench --bench driver -- --scheme aclwr --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth)`
end

function build_cmd(p::ALOSTW)
    `cargo bench --bench driver -- --scheme a_lostw --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth)`
end

function build_cmd(p::GCTC)
    `cargo bench --bench driver -- --scheme gctc --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth) --l $(p.l)`
end

function build_cmd(p::Hiberella)
    `cargo bench --bench driver -- --scheme hiberella --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth) --l_k $(p.l_k) --l_c $(p.l_c)`
end

function build_cmd(p::IBKEM1)
    `cargo bench --bench driver -- --scheme ibkem1 --algorithm $(p.algorithm) --id_len $(p.id_len) --gamma $(p.gamma) --k $(p.k)`
end

function build_cmd(p::HIBKEM1)
    `cargo bench --bench driver -- --scheme hibkem1 --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth) --max_depth $(p.max_depth) --gamma $(p.gamma) --k $(p.k)`
end

function build_cmd(p::UnboundedHIBE)
    `cargo bench --bench driver -- --scheme unbounded_hibe --algorithm $(p.algorithm) --id_len $(p.id_len) --usk_depth $(p.usk_depth) --ct_depth $(p.ct_depth) --gamma $(p.gamma) --k $(p.k)`
end

mutable struct BMContext
    min_time::Millisecond
    max_time::Millisecond
    total_time::Millisecond

    outdir::AbstractString
    num_fails::Int
    bm_id::Int
    BMContext(outdir) =
        new(Millisecond(typemax(Int)), Millisecond(0), Millisecond(0), outdir, 0, 1)
end

function run_cmd!(bmc, cmd)
    out = IOBuffer()
    err = IOBuffer()
    try
        start = now()
        @info "running $cmd"
        run(cmd, devnull, out, err)
        duration = now() - start
        @info "completed ($duration)"
        bmc.min_time = min(bmc.min_time, duration)
        bmc.max_time = max(bmc.max_time, duration)
        bmc.total_time += duration

        return read(seekstart(out), String)
    catch e
        if isa(e, ProcessFailedException)
            bmc.num_fails += 1
            err_file = bmc.outdir * "/" * "run_failure_$(bmc.bm_id).log"
            @error "failed to run command $cmd"
            @error "saving cmd, stdout and stderr to '$err_file'"
            out = read(seekstart(out), String)
            err = read(seekstart(err), String)
            open(err_file, "w+") do f
                println(f, cmd)
                println(f, "stdout", out)
                println(f, "stderr", err)
            end
        else
            rethrow(e)
        end
    end
end

function convert_unit(value, unit)
    factors = Dict(
        "ps" => 1e-9,
        "ns" => 1e-6,
        "\ub5s" => 1e-3,
        "\u3bcs" => 1e-3, # Handle alternative unicode points for greek mu
        "ms" => 1e0,
        "s" => 1e3,
    )
    value * factors[unit]
end

function parse_output(str)
    regex =
        r".*time:\s+\[\d+\.\d+ (?:ps|ns|μs|µs|ms|s) (\d+\.\d+) (ps|ns|μs|µs|ms|s) \d+\.\d+ (?:ps|ns|μs|µs|ms|s)\]"
    ms = []
    for line in split(str, '\n')
        m = match(regex, line)
        if !isnothing(m)
            t = parse(Float64, m[1])
            u = m[2]
            t = convert_unit(t, u)
            push!(ms, (t, "ms"))
        end
    end
    if length(ms) != 1
        @error "unexpected output format"
        return missing, "ms"
    end
    only(ms)
end

function gen_df(p::BB, time, unit)
    DF.DataFrame(
        "scheme" => "bb",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => missing,
        "ct_depth" => missing,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::BF, time, unit)
    DF.DataFrame(
        "scheme" => "bf",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => missing,
        "ct_depth" => missing,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::ACLWR, time, unit)
    DF.DataFrame(
        "scheme" => "aclwr",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::ALOSTW, time, unit)
    DF.DataFrame(
        "scheme" => "a_lostw",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::GCTC, time, unit)
    DF.DataFrame(
        "scheme" => "aclwr",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => missing,
        "l" => p.l,
        "l_k" => missing,
        "l_c" => missing,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::Hiberella, time, unit)
    DF.DataFrame(
        "scheme" => "hiberella",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => p.l_k,
        "l_c" => p.l_c,
        "k" => missing,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::IBKEM1, time, unit)
    DF.DataFrame(
        "scheme" => "ibkem1",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => missing,
        "ct_depth" => missing,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => p.k,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::HIBKEM1, time, unit)
    DF.DataFrame(
        "scheme" => "hibkem1",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => p.max_depth,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => p.k,
        "gamma" => missing,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function gen_df(p::UnboundedHIBE, time, unit)
    DF.DataFrame(
        "scheme" => "unbounded_hibe",
        "algorithm" => p.algorithm,
        "id_len" => p.id_len,
        "usk_depth" => p.usk_depth,
        "ct_depth" => p.ct_depth,
        "max_depth" => missing,
        "l" => missing,
        "l_k" => missing,
        "l_c" => missing,
        "k" => p.k,
        "gamma" => p.gamma,
        "time" => round(time; digits = 4),
        "unit" => unit,
    )
end

function process_output!(bmc, param, res)
    @info "parsing output"
    time, unit = parse_output(res)
    if ismissing(time)
        err_file = bmc.outdir * "/" * "parse_failure_$(bmc.bm_id).log"
        @error "could not parse output"
        @error "saving raw output to '$err_file'"
        open(err_file, "w+") do f
            println(f, res)
        end
        return
    end
    df = gen_df(param, time, unit)
    out_file = bmc.outdir * "/" * "timings.csv"
    CSV.write(out_file, df, append = true)
end

function main()
    timestamp = string(round(Int, datetime2unix(now())))
    out_dir = "./benchmarks_$timestamp"
    mkdir(out_dir)

    empty = DF.DataFrame(
        scheme = String[],
        algorithm = String[],
        id_len = String[],
        usk_depth = String[],
        ct_depth = String[],
        max_depth = String[],
        l = String[],
        l_k = String[],
        l_c = String[],
        k = String[],
        gamma = String[],
        time = String[],
        unit = String[],
    )
    CSV.write(out_dir * "/" * "timings.csv", empty, headers = true)

    bmc = BMContext(out_dir)

    params = filter(p -> p.algorithm == "decrypt", generate_all_params())
    num_params = length(params)
    @info "writing output to '$out_dir'"
    for p in params
        @info "running benchmark $(bmc.bm_id) / $num_params"
        c = build_cmd(p)
        r = run_cmd!(bmc, c)
        if !isnothing(r)
            process_output!(bmc, p, r)
        end
        bmc.bm_id += 1
    end
    @info "done ($(bmc.num_fails) benchmarks failed)"
    @info "total runtime: $(bmc.total_time)"
    @info "min time: $(bmc.min_time)"
    @info "max time: $(bmc.max_time)"
end

main()
