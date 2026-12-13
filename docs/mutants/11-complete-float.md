Not caught before this row: 19. Killed by this row: 0. Listed as equivalent: 19.

# Mutants 11: complete, float, Jacobi, modular group and nome

This row could not run cargo-mutants (the run was not permitted in its session), so the list is the one of
the row's task. Lines moved since the named commit; each place is found by its function and operator.
The earlier rows 7, 8, 9 and 10 reviewed the same 19 mutants and found no input that tells one from the
real code. No mutant showed a defect in the real code. `tests/mutants_11_complete_float.rs` pins the
boundary facts that three of the reasons use.

| Location | Mutation | Reason |
|---|---|---|
| `ellipe`, `let four = T::TWO * T::TWO;` | `*` to `+` | Two times two and two plus two are both exactly 4. |
| `ellipe`, `if c1.abs() <= T::EPSILON * a` | `*` to `/` | The stop moves by at most one AGM step, and the skipped change of `s` is below half an ulp (see `docs/mutants/9-complete-float.md`). |
| `carlson_rc`, `if y < T::ZERO` | `<` to `<=` | `y == 0` returns `InvalidInput` before this line, so the test never sees zero. |
| `incomplete`, `if m > T::ZERO` | `>` to `>=` | `m == 0` returns `phi` at the top of the function, so equality is not reachable. |
| `ellippi_incomplete`, `if m > T::ZERO` | `>` to `>=` | At `m = 0` both forms of `y` give exactly 1. |
| `ellippi_incomplete`, `if n > T::ZERO` | `>` to `>=` | At `n = 0` both forms of `p` give exactly 1. |
| `f32_from_f64`, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is clear and OR equals XOR. |
| `f32_from_f64`, `if exponent < 897` (shift) | `<` to `<=` | At exponent 897 the shift `926 - 897` is 29, the same as the other branch. |
| `f32_from_f64`, `if exponent < 897` (biased) | `<` to `<=` | At exponent 897 both branches give 0. |
| `f32_from_f64`, `sign \| magnitude` | `\|` to `^` | `magnitude` is at most `0x7fff_ffff`, so bit 31 is clear and OR equals XOR. |
| `sn_cn_dn_am`, `while c_prev.abs() > T::EPSILON * a_prev` | `*` to `/` | The stop moves by at most one Landen step, and the skipped step `c^2 / (4 a)` is below half an ulp. |
| `sn_cn_dn_am`, `(T::TWO * T::TWO) * a_n` | `*` to `+` | Two times two and two plus two are both exactly 4. |
| `jacobi_sn_cn_dn_any_m`, `if m > T::ONE` | `>` to `>=` | At `m = 1` the reciprocal path gives the bits of the direct path (test `any_m_at_one_has_the_bits_of_the_direct_path`). |
| `jacobi_sn_cn_dn_any_m`, `else if m < T::ZERO` | `<` to `<=` | At `m = 0` the negative path has `n = 1`, `r = 1` and dn exactly 1 (test `any_m_at_zero_gives_circular_functions_and_dn_one`). |
| `matrix_integer`, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is clear and OR equals XOR. |
| `reduce_tau`, `m[2] < T::ZERO \|\| ...` | `<` to `<=` | `m[2] == 0` with `m[3] == 0` cannot occur because the matrix has determinant 1. |
| `reduce_tau`, `m[2] < T::ZERO \|\| ...` | `<` to `==` | With `m[2] == 0` the matrix is `(1, b, 0, 1)`, so `m[3]` is 1 and both tests are false. |
| `parameter_from_nome`, `if t3 < T::EPSILON / 8` | `<` to `<=` | At equality the next terms of `s2` and `s3` (both at least 1) are below a quarter ulp. |
| `parameter_from_nome`, `if t3 < T::EPSILON / 8` | `/` to `*` | The skipped terms fall as `q^(2n+1)` and stay below half an ulp of `s3` for the accepted q. |
