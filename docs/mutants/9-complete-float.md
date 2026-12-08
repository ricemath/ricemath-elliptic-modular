Not caught before this row: 19. Killed by this row: 0. Listed as equivalent: 19.

# Mutants 9: complete, float, Jacobi, modular group and nome

The 19 mutants are the ones that `docs/mutants/7-complete-modular-group.md` and
`docs/mutants/8-complete-float.md` list as equivalent. This row did not run cargo-mutants (the run was
not permitted in its session), so the list is the one of the row's task. No mutant showed a defect in
the real code.

This row checked the numerical cases again with temporary programs that repeat each iteration with
both stop rules. They are not part of the repository.

- `ellipe` and `sn_cn_dn_am` stops: for every `f32` `m` in `(0, 1)`, and for `ellipe` also every
  negative `f32` `m` above `-2^127`, no input where the two rules differ moves the mean `a` in the
  extra step. A sample of `f64` inputs (600 million `m` in `(0, 1)`, and for `ellipe` also 600 million
  negative `m`) gave the same result. For `f64` this is a sample, not a proof.
- `parameter_from_nome` stop: both mutants give the same bits for every `f32` `q` in `(0, 0.9)` and
  for 300 million `f64` `q` in that range.

Rows 7 and 8 say that the mean of `ellipe` is at most 1. That is true only for `m >= 0`: for `m < 0`
the mean is above 1 and the mutant stops later, not earlier. The result is the same.

| Location | Mutation | Why no test can see it |
|---|---|---|
| src/complete.rs:120 (`ellipe`) col 23 | `*` to `+` | Both operands are `T::TWO`, and `2 * 2` and `2 + 2` are both exactly 4. |
| src/complete.rs:131 (`ellipe`) col 35 | `*` to `/` | Where the two stops differ, the one step that is added or skipped leaves `a` unchanged and its term `p * csq` is far below half an ulp of `s` (checked as above). |
| src/complete.rs:267 (`carlson_rc`) col 10 | `<` to `<=` | `y == T::ZERO` returns `InvalidInput` just before, so zero never reaches this test. |
| src/complete.rs:315 (`incomplete`) col 18 | `>` to `>=` | The function returns `phi` for `m == T::ZERO` before this line. |
| src/complete.rs:493 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `m = ±0` both branches give exactly 1. |
| src/complete.rs:498 (`ellippi_incomplete`) col 18 | `>` to `>=` | At `n = ±0` both branches give exactly 1. |
| src/float.rs:258 (`f32_from_f64`) col 36 | `\|` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear. |
| src/float.rs:259 (`f32_from_f64`) col 33 | `<` to `<=` | At `exponent == 897` both branches give the shift 29. |
| src/float.rs:266 (`f32_from_f64`) col 34 | `<` to `<=` | At `exponent == 897` both branches give the bias 0. |
| src/float.rs:274 (`f32_from_f64`) col 25 | `\|` to `^` | `magnitude` is at most `0x7fff_ffff`, so it shares no bit with `sign`. |
| src/jacobi.rs:91 (`sn_cn_dn_am`) col 37 | `*` to `/` | Where the two stops differ, the real code's extra step leaves `a` unchanged and its `asin` correction is far below half an ulp of `phi` (checked as above). |
| src/jacobi.rs:97 (`sn_cn_dn_am`) col 48 | `*` to `+` | Both operands are `T::TWO`, and `2 * 2` and `2 + 2` are both exactly 4. |
| src/jacobi.rs:307 (`jacobi_sn_cn_dn_any_m`) col 10 | `>` to `>=` | At `m = 1` the reciprocal path has `r = 1` and parameter 1, where `cn` and `dn` are the same value, so the swap and the division change nothing. |
| src/jacobi.rs:311 (`jacobi_sn_cn_dn_any_m`) col 17 | `<` to `<=` | At `m = ±0` the negative path has `n = r = 1` and a zero parameter, which gives `dn = 1`, so every division is by 1. |
| src/modular_group.rs:93 (`matrix_integer`) col 32 | `\|` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear. |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `<=` | `m[2]` and `m[3]` cannot both be 0 in a matrix of determinant 1. |
| src/modular_group.rs:205 (`reduce_tau`) col 51 | `<` to `==` | `m[2] == 0` means a pure translation, because each inversion raises `Im t`, so `m[3]` is 1 and neither `< 0` nor `== 0` holds. |
| src/nome.rs:159 (`parameter_from_nome`) col 15 | `<` to `<=` | When `t3` equals the limit, one more step adds terms below half an ulp of `s2` and `s3`. |
| src/nome.rs:159 (`parameter_from_nome`) col 28 | `/` to `*` | With `q < 0.9`, the terms that the earlier stop `t3 < 8 EPSILON` skips are below half an ulp of `s2` and `s3`. |
