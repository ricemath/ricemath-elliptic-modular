Not caught before this row: 19. Killed by this row: 0. Listed as equivalent: 19.

# Mutants 8: complete, float, Jacobi, modular group and nome

The 19 mutants are the ones listed as equivalent in `docs/mutants/7-complete-modular-group.md`; a new
run of cargo-mutants 27.1.0 on the five files still reports them as MISSED, and a review of each place
in the code found no input that tells the mutant from the real code. No mutant showed a defect in the
real code. The tests in `tests/mutants_8_complete_float.rs` pin the code facts that the reasons below
depend on: at `m = 1`, `0` and `-0` the any-m Jacobi function gives the bits of the direct function
(f64 and f32), `dn(u | 0)` is exactly 1, and the matrix of `reduce_tau` has determinant 1, `c >= 0`,
and `d = 1` when `c = 0`.

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/complete.rs:120 (`ellipe`) col 23 | `*` to `+` | Both operands are `T::TWO`, and `2 * 2` and `2 + 2` are both exactly 4. |
| src/complete.rs:131 (`ellipe`) col 35 | `*` to `/` | With `0 < a <= 1` the stop `c1 <= EPSILON / a` stops at most one AGM step early, and `c1` falls quadratically, so the skipped change `p * c1^2` of `s` and of `a` is below half an ulp of the result. |
| src/complete.rs:267 (`carlson_rc`) col 10 | `<` to `<=` | `y == T::ZERO` (both signed zeros) returns `InvalidInput` at line 261, so `y == 0` never reaches this test. |
| src/complete.rs:315 (`incomplete`) col 18 | `>` to `>=` | `incomplete` returns `phi` for `m == T::ZERO` before this line, so equality is not reachable. |
| src/complete.rs:493 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `m = ±0` both branches give exactly 1: `(1 - 0) + 0 * c * c` and `1 - 0 * s * s`. |
| src/complete.rs:498 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `n = ±0` both branches give exactly 1: `(1 - 0) + 0 * c * c` and `1 - 0 * s * s`. |
| src/float.rs:258 (`f32_from_f64`) col 36 | `\|` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear and OR equals XOR. |
| src/float.rs:259 (`f32_from_f64`) col 33 | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - 897` equals the normal shift 29. |
| src/float.rs:266 (`f32_from_f64`) col 34 | `<` to `<=` | At `exponent == 897` the normal bias `(897 - 897) << 23` is 0, the same as the subnormal branch. |
| src/float.rs:274 (`f32_from_f64`) col 25 | `\|` to `^` | `magnitude` is at most `0x7fff_ffff`, so bit 31 is clear and `sign \| magnitude` equals `sign ^ magnitude`. |
| src/jacobi.rs:91 (`sn_cn_dn_am`) col 37 | `*` to `/` | With `0 < a_prev <= 1` the Landen stop `c <= EPSILON / a` stops at most one step early, and the skipped step `c^2 / (4 a)` is below half an ulp of the result. |
| src/jacobi.rs:97 (`sn_cn_dn_am`) col 48 | `*` to `+` | Both operands are `T::TWO`, and `2 * 2` and `2 + 2` are both exactly 4. |
| src/jacobi.rs:307 (`jacobi_sn_cn_dn_any_m`) col 10 | `>` to `>=` | At `m = 1` the reciprocal path calls `jacobi_sn_cn_dn(u, 1)`, whose `m == 1` branch gives equal cn and dn, so `(s / 1, d, c)` is the direct result (pinned by `any_m_at_one_and_zero_equals_the_direct_path_in_f64`). |
| src/jacobi.rs:311 (`jacobi_sn_cn_dn_any_m`) col 17 | `<` to `<=` | At `m = ±0` the negative path has `n = 1`, `r = 1` and parameter `∓0`, for which Landen does no step and dn is exactly 1, so `s / 1`, `c / 1` and `1 / 1` are the direct result (pinned by `any_m_at_zero_gives_dn_exactly_one`). |
| src/modular_group.rs:93 (`matrix_integer`) col 32 | `\|` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear and OR equals XOR. |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `<=` | `m[2] == 0` with `m[3] == 0` cannot occur because the matrix has determinant 1 (pinned by `reduced_matrix_has_unimodular_normalised_bottom_row`). |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `==` | When `m[2] == 0` the matrix is a translation `(1, b, 0, 1)` with `m[3] = 1`, so `m[3] < 0` and `m[3] == 0` are both false (pinned by `reduced_matrix_has_unimodular_normalised_bottom_row`). |
| src/nome.rs:159 (`parameter_from_nome`) col 15 | `<` to `<=` | At `t3 == EPSILON / 8` the next terms of `s2` and `s3` (both sums at least 1) are below a quarter ulp, so one more step changes no bit. |
| src/nome.rs:159 (`parameter_from_nome`) col 28 | `/` to `*` | The terms skipped by the stop `t3 < 8 EPSILON` fall as `q^(2n+1)` while `s3` is at least 1, so they stay below half an ulp of `s3` and of `s2` for the accepted q. |
