divs(n) = [d for d=1:n if n % d == 0]

function gen_id(n)
    @assert n <= 26
    ascii_a = codepoint('A')
    join((Char(i) for i=ascii_a:ascii_a+n), '.')
end

function gen_id_extensions(n_k, n_c)
    @assert n_k < n_c
    usk_id = gen_id(n_k)
    ct_id = gen_id(n_c)
    ascii_a = codepoint('A')
    exts = [string(Char(i)) for i=ascii_a+n_k+1:ascii_a+n_c]
    usk_id, ct_id, exts
end


function test_decrypt_ok(file, l_k, n_c_max, test_id=0)
    function template(name, l_k, l_c, usk_id, ct_id)
        """
        #[test]
        fn hiberella_auto_gen_test_$(name)() {
           const KEY_PARTITION_SIZE: usize = $(l_k);
           const CT_PARTITION_SIZE: usize = $(l_c);
           let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
           test_hibe_decrypt_ok(scheme, "$(usk_id)", "$(ct_id)");
         }
         """
    end

    for l_c=divs(l_k)
        for n_c=1:n_c_max
            for n_k=1:n_c
                usk_id = gen_id(n_k)
                ct_id = gen_id(n_c)
                code = template(test_id, l_k, l_c, usk_id, ct_id)
                println(file, code)
                test_id += 1
            end
        end
    end
    test_id
end


function test_multi_delegate_ok(file, l_k, n_c_max, test_id=0)
    function template(name, l_k, l_c, usk_id, ct_id, exts)
        exts = map(exts) do s
            "String::from(\"$s\")"
        end
        exts = join(exts, ", ")
        """
        #[test]
        fn hiberella_auto_gen_test_$(name)() {
           const KEY_PARTITION_SIZE: usize = $(l_k);
           const CT_PARTITION_SIZE: usize = $(l_c);
           let scheme = Hiberella::new(KEY_PARTITION_SIZE, CT_PARTITION_SIZE);
           test_hibe_multi_delegate_ok(
                scheme,
                "$(usk_id)",
                "$(ct_id)",
                vec![$(exts)],
           );
         }
         """
    end

    for l_c=divs(l_k)
        for n_c=1:n_c_max
            for n_k=1:n_c-1
                usk_id, ct_id, exts = gen_id_extensions(n_k, n_c)
                code = template(test_id, l_k, l_c, usk_id, ct_id, exts)
                println(file, code)
                test_id += 1
            end
        end
    end
    test_id
end


# We pick 6, because 6 = 2*3 is smallest number with non-trivial, different divisors.
# Since 4 = 2*2 and 2 = 4/2, wrong code using `2` when it should use `4/2` would pass tests.
const L_K = 6

# We pick N_C_MAX = 15 > 2*6, because we want at least 2 filled primary partitions of
# size L_K = 6 and then also some partially/fully filled secondary partitions
const N_C_MAX = 15


function main()
    test_id = 0
    file = stdout

    header = """
    mod common;
    pub use common::*;

    use ibe_schemes::pes::hiberella::Hiberella;
        """

    println(file, header)
    
    test_id = test_decrypt_ok(file, L_K, N_C_MAX, test_id)
    test_id = test_multi_delegate_ok(file, L_K, N_C_MAX, test_id)
end

main()
