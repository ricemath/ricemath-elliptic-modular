Not caught before this row: 21. Killed by this row: 2. Listed as equivalent: 19.

# Mutants 7: complete, modular group, float, Jacobi and nome

Killed: `src/modular_group.rs` line 95 (`matrix_integer`) col 21 `<<` to `>>` and col 34 `-` to `/`.
The unit test `matrix_integer_above_the_53_bit_significand` decodes 2^53 + 2, -2^55 and 3 * 2^61; the
test `reduction_of_a_translation_with_a_53_bit_integer` in `tests/mutants_7_complete_modular_group.rs`
reduces tau = 2^52 + 5 + i, where exponent / 1075 = 1 doubles the entry `b` and changes the eta root.

## Equivalent mutants

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/complete.rs:120 (`ellipe`) col 23 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/complete.rs:131 (`ellipe`) col 35 | `*` to `/` | The AGM stop `c1 <= EPSILON / a` (with 0 < a <= 1) stops at most one step early, and that step changes `a` and `s` by about `c1^2 / (4 a)`, below half an ulp; a sweep of 20000 values of m in f64 and f32 gave the same bits. |
| src/complete.rs:267 (`carlson_rc`) col 10 | `<` to `<=` | `y == 0` returns `InvalidInput` two lines above, so `y <= 0` and `y < 0` select the same inputs. |
| src/complete.rs:315 (`incomplete`) col 18 | `>` to `>=` | `m == 0` returns `Ok(phi)` at the top of the function, so `m >= 0` and `m > 0` select the same inputs. |
| src/complete.rs:493 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `m = 0` both branches compute exactly 1: `(1 - 0) + 0 * c * c` and `1 - 0 * s * s`. |
| src/complete.rs:498 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `n = 0` both branches compute exactly 1: `(1 - 0) + 0 * c * c` and `1 - 0 * s * s`. |
| src/float.rs:258 (`f32_from_f64`) col 36 | `\|` to `^` | `fraction` is masked to bits 0..51, so bit 52 is clear and or equals xor. |
| src/float.rs:259 (`f32_from_f64`) col 33 | `<` to `<=` | At `exponent == 897` both branches give `shift = 29` (926 - 897 = 29). |
| src/float.rs:266 (`f32_from_f64`) col 34 | `<` to `<=` | At `exponent == 897` both branches give `biased = 0` ((897 - 897) << 23 = 0). |
| src/float.rs:274 (`f32_from_f64`) col 25 | `\|` to `^` | `magnitude` is at most `0x7fff_ffff`, so bit 31 is clear and `sign \| magnitude` equals `sign ^ magnitude`. |
| src/jacobi.rs:91 (`sn_cn_dn_am`) col 37 | `*` to `/` | The Landen stop `c <= EPSILON / a` (with 0 < a <= 1) stops at most one step early, and the skipped step `c^2 / (4 a)` is below half an ulp; a sweep of 20000 values of m at 8 values of u in f64 and f32 gave the same bits. |
| src/jacobi.rs:97 (`sn_cn_dn_am`) col 48 | `*` to `+` | `T::TWO * T::TWO` and `T::TWO + T::TWO` are both exactly 4. |
| src/jacobi.rs:307 (`jacobi_sn_cn_dn_any_m`) col 10 | `>` to `>=` | At `m = 1` the reciprocal path calls `jacobi_sn_cn_dn(u, 1)`, whose `m == 1` branch returns the same bits for cn and dn, so the swap `(s / 1, d, c)` is the direct result. |
| src/jacobi.rs:311 (`jacobi_sn_cn_dn_any_m`) col 17 | `<` to `<=` | At `m = 0` the negative path has `n = 1`, `r = 1` and parameter `-0`, for which Landen does no step and dn is exactly 1, so `s / 1`, `c / 1` and `1 / 1` are the direct result. |
| src/modular_group.rs:93 (`matrix_integer`) col 32 | `\|` to `^` | `fraction` is masked to bits 0..51, so bit 52 is clear and or equals xor. |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `<=` | `m[2] == 0` with `m[3] == 0` cannot occur because the matrix has determinant 1. |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `==` | The loop never applies two inversions without a translation between them (after an inversion the norm is above 1), so `m[2] == 0` only for `m = (1, b, 0, 1)` with `m[3] = 1`, and both tests are false. |
| src/nome.rs:159 (`parameter_from_nome`) col 15 | `<` to `<=` | At `t3 == EPSILON / 8` the next terms of s2 and s3 (both at least 1) are below a quarter ulp, so one more step changes no bit. |
| src/nome.rs:159 (`parameter_from_nome`) col 28 | `/` to `*` | For q below 0.9 the terms skipped by the stop `t3 < 8 EPSILON` are smaller than half an ulp of s3 (it grows with q while q^(2n+1) shrinks); a sweep of 20000 values of q in f64 and f32 gave the same bits. |
