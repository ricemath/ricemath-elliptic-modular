Not caught before this row: 10. Killed by this row: 0. Listed as equivalent: 10.

# Mutants 10: complete and float

This row did not run cargo-mutants (the run was not permitted in its session), so the list is the one of
the row's task. Lines moved since the named commit; each place is found by its function and operator.
No mutant showed a defect in the real code, and no test can tell any of them from the real code.

| Location | Mutation | Reason |
|---|---|---|
| `ellipe`, `let four = T::TWO * T::TWO;` | `*` to `+` | Two times two and two plus two are both exactly 4 in binary floating point. |
| `ellipe`, `if c1.abs() <= T::EPSILON * a` | `*` to `/` | The stop only moves by one AGM step, and the next step changes the sum `s` by less than the rounding of the result (see `docs/mutants/9-complete-float.md`). |
| `carlson_rc`, `if y < T::ZERO` | `<` to `<=` | The check above returns `InvalidInput` for `y == 0`, so the branch never sees zero. |
| `incomplete`, `if m > T::ZERO` (form of `y`) | `>` to `>=` | At `m == 0` both forms give exactly `1`, because `(1 - 0) + 0 * c * c` and `1 - 0 * s * s` are both `1`. |
| `ellippi_incomplete`, `if m > T::ZERO` (form of `y`) | `>` to `>=` | At `m == 0` both forms give exactly `1`, as in `incomplete`. |
| `ellippi_incomplete`, `if n > T::ZERO` (form of `p`) | `>` to `>=` | At `n == 0` both forms give exactly `1`, because `0 * c * c` and `0 * s * s` are `0`. |
| `f32_from_f64`, `fraction \| (1_u64 << 52)` | `\|` to `^` | `fraction` is masked to 52 bits, so bit 52 is never set in it and `\|` and `^` give the same value. |
| `f32_from_f64`, `if exponent < 897` (shift) | `<` to `<=` | At exponent 897 the shift is `926 - 897 = 29`, the same as the other branch. |
| `f32_from_f64`, `if exponent < 897` (biased) | `<` to `<=` | At exponent 897 the first branch gives `0` and the second gives `(897 - 897) << 23 = 0`. |
| `f32_from_f64`, `sign \| magnitude` | `\|` to `^` | `sign` is only bit 31 and `magnitude` is at most `0x7f80_0000` plus a payload below bit 31, so they share no bit. |
