Previously uncaught: 9; killed by this row: 0; equivalent: 9.

Each of the 9 mutants was applied by hand, one at a time, and the full `cargo test --offline`
suite passed with each one; the code facts below show that no test can tell them from the real
code. The tests in `tests/mutants_6_complete_float.rs` pin those facts: f32 conversion bits
against IEEE round-to-nearest-even (`as f32`) at exponents 872 to 899 and near overflow, the sign
of zero, infinity and NaN, rejection of a signed-zero `y` in `carlson_rc`, the `m = ±0` paths of
F, E and Pi, and convergence of `ellipe` at extreme AGM means in both widths.

| Location | Mutation | Reason |
|---|---|---|
| `src/complete.rs:120:23`, `ellipe` | `*` to `+` | Both operands are `T::TWO`, so `2 * 2` and `2 + 2` are both exactly four in f32 and f64. |
| `src/complete.rs:131:35`, `ellipe` | `*` to `/` | `c1` falls quadratically, so either threshold stops at most a few steps apart, and the omitted or added terms `p * csq` and the change of `a` are below half an ulp of the result. |
| `src/complete.rs:267:10`, `carlson_rc` | `<` to `<=` | The `y == T::ZERO` check above returns `InvalidInput` for both signed zeros, so `y == 0` never reaches this comparison. |
| `src/complete.rs:315:18`, `incomplete` | `>` to `>=` | `incomplete` returns `phi` when `m == T::ZERO` (both signed zeros) before this line, so equality is unreachable. |
| `src/complete.rs:493:18`, `ellippi_incomplete` | `>` to `>=` | At `m = ±0` both branches give exactly one, because `(1 - m) + m*c*c` and `1 - m*s*s` add or subtract a signed zero to one. |
| `src/float.rs:258:36`, `f32_from_f64` | `\|` to `^` | `fraction` is masked to bits 0 to 51, so bit 52 is clear and OR equals XOR. |
| `src/float.rs:259:33`, `f32_from_f64` | `<` to `<=` | At `exponent == 897` the subnormal shift `926 - 897` equals the normal shift 29. |
| `src/float.rs:266:34`, `f32_from_f64` | `<` to `<=` | At `exponent == 897` the normal bias `(897 - 897) << 23` is zero, the same as the subnormal branch. |
| `src/float.rs:274:25`, `f32_from_f64` | `\|` to `^` | `magnitude` is at most `0x7fff_ffff` (NaN with payload, infinity or a packed finite value), so bit 31 is clear and OR equals XOR with `sign`. |

No mutant showed a defect in the real code.
