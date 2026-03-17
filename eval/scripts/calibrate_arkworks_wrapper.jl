import LinearRegression
import CSV


"""
Parse a single output line from Rust's criterion library.

Return `nothing` if line does not match.

Example:
```
julia> parseline("test fr_add ... bench:           4 ns/iter (+/- 0)")
("fr_add", 4)
```
"""
function parseline(line)
    regex = r"^test ([^\.]+) ... bench: \s* ([0123456789.,]+) ns/iter \(\+\/- [0123456789.,]+\)$"
    m = match(regex, line)
    if isnothing(m)
        return nothing
    end
    name, time = m
    name, parse(Int, filter(c -> c != ',', time))
end


function collect_perf_data!(res, trgt, name)
    cmd = `cargo bench --bench $trgt $name -- --output-format=bencher`
    out = read(cmd, String)
    for line in split(out, '\n')
        tmp = parseline(line)
        if !isnothing(tmp)
            res[tmp[1]] = tmp[2]
        end
    end
end


"""
Collect numeric parameters from dictionary keys ending with "/N".

Example
```
julia> d = Dict("g1_msm/3" => 4, "g1_msm/11" => 5)
2-element Vector{Int64}:
  3
 11
```
"""
function _collect_parameters(dict)
    regex = r"^[^/]+/(\d+)$"
    ks = collect(keys(dict))
    map(ks) do k
        m = match(regex, k)
        @assert !isnothing(m)
        parse(Int, m[1])
    end
end


function compute_threshold(est_naive, perf_data, name_opt)
    data = filter(perf_data) do (k, v)
        occursin(name_opt, k)
    end

    sizes_opt = _collect_parameters(data)
    times_opt = [perf_data["$(name_opt)/$s"] for s in sizes_opt]

    # estimated time for optimized algorithm (size N) is:
    lr = LinearRegression.linregress(sizes_opt, times_opt)
    s1 = LinearRegression.slope(lr)[1]
    b1 = LinearRegression.bias(lr)
    f(N) = s1*N + b1

    sizes_naive = sizes_opt
    times_naive = map(est_naive, sizes_naive)
    
    # estimated time for naive algorithm (size N) is:
    lr = LinearRegression.linregress(sizes_naive, times_naive)
    s2 = LinearRegression.slope(lr)[1]
    b2 = LinearRegression.bias(lr)
    g(N) = s2*N + b2

    # intersection of f and g at
    x = (b2 - b1) / (s1 - s2)

    @assert f(x-1) > g(x-1) "naive algorithm is faster for N -> ∞"

    round(Int, x)
end


# TODO: rewrite this script to use DataFrames instead
function main()
    RERUN_BENCHMARKS = false

    perf_data = Dict()
    if RERUN_BENCHMARKS
        collect_perf_data!(perf_data, "g1", "add")
        collect_perf_data!(perf_data, "g1", "scalar_mul")
        collect_perf_data!(perf_data, "g1", "msm")
        collect_perf_data!(perf_data, "g1", "batch_mul")
        
        collect_perf_data!(perf_data, "g2", "add")
        collect_perf_data!(perf_data, "g2", "scalar_mul")
        collect_perf_data!(perf_data, "g2", "msm")
        collect_perf_data!(perf_data, "g2", "batch_mul")
    else
        file = CSV.File("./eval/calibration.csv")
        for line in file
            op = convert(String, line.operation)
            perf_data[op] = line.time
        end
    end

    t1 = compute_threshold(perf_data, "g1_msm") do n
        # estimate costs of "naive" n-MSM
        n*(perf_data["g1_scalar_mul"] + perf_data["g1_add"])
    end
    println("g1_msm threshold: $t1")

    t2 = compute_threshold(perf_data, "g2_msm") do n
        # estimate costs of "naive" n-MSM
        n*(perf_data["g2_scalar_mul"] + perf_data["g2_add"])
    end
    println("g2_msm threshold: $t2")
    
    t3 = compute_threshold(perf_data, "g1_batch_mul") do n
        # estimate costs of "naive" n scalar muls
        n*perf_data["g1_scalar_mul"]
    end
    println("g1_batch_mul threshold: $t3")
    
    t4 = compute_threshold(perf_data, "g2_batch_mul") do n
        # estimate costs of "naive" n scalar muls
        n*perf_data["g2_scalar_mul"]
    end
    println("g2_batch_mul threshold: $t4")
end

main()
