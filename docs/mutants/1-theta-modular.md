Previously missed: 29; killed by this row: 15; proven equivalent: 4; unresolved: 10.

Partial verification: cargo-mutants 27.1.0 tested exactly the 29 listed survivors and the one listed timeout against the library tests and `tests/mutants_1_theta_modular.rs`; it reported 15 caught, 14 missed and one timeout.

The broad six-file scan found 1,278 candidates and was interrupted after its passing baseline and initial candidates; the full requested before/after scans are not complete. All selected MISSED mutations appear below. A survivor is called equivalent only when its code fact proves equality.

Locations below refer to the current source. Original theta lines 107, 136 and 140 are now 109, 135 and 139; original Weierstrass lines 319, 323, 324 and 325 are now 327, 331, 332 and 333.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `src/complete.rs:120:23` | `replace * with +` | Equivalent: Both operands are exactly two, so multiplication and addition both produce exactly four in f32 and f64. |
| `src/complete.rs:131:35` | `replace * with /` | Unresolved: The mutation changes the convergence threshold from epsilon times a to epsilon divided by a; no equivalence proof or distinguishing regression has been established. |
| `src/jacobi.rs:92:22` | `replace > with >=` | Caught: the equality-boundary test keeps a maximum finite argument from unnecessary doubling. |
| `src/jacobi.rs:92:35` | `replace * with /` | Unresolved: The mutation changes the Landen stopping threshold after a leaves one; the current regressions do not distinguish those stopping decisions. |
| `src/jacobi.rs:101:49` | `replace * with +` | Equivalent: Both operands are exactly two, so multiplication and addition both produce exactly four in f32 and f64. |
| `src/modular.rs:83:21` | `replace * with +` | Caught: the slow-nome Eisenstein test requires nonconvergence after the 64-term bound. |
| `src/modular.rs:100:35` | `replace / with *` | Caught: the independent eta^24 identity detects premature product termination. |
| `src/modular.rs:327:17` | `replace - with +` | Unresolved: Adding rather than subtracting the rounded real coordinate changes the removed period by an even integer, but floating-point equivalence has not been proved. |
| `src/modular.rs:331:19` | `replace / with *` | Unresolved: The rounded lattice index changes when division is replaced by multiplication, but the theta-zero pole check masks the tested examples. |
| `src/modular.rs:332:14` | `delete -` | Unresolved: Changing the sign of the real-coordinate correction is masked by the theta-zero pole check in the tested examples. |
| `src/modular.rs:333:34` | `delete -` | Unresolved: Changing the sign of the imaginary-coordinate correction is masked by the theta-zero pole check in the tested examples. |
| `src/modular_group.rs:161:38` | `replace < with <=` | Caught: exact squared-norm equality must return the identity reduction matrix. |
| `src/modular_group.rs:174:51` | `replace < with ==` | Equivalent: When c is zero the determinant-one integer matrix has nonzero d, so neither equality nor non-strict comparison changes the d < 0 result. |
| `src/modular_group.rs:174:51` | `replace < with <=` | Equivalent: When c is zero the determinant-one integer matrix has nonzero d, so neither equality nor non-strict comparison changes the d < 0 result. |
| `src/nome.rs:103:70` | `replace + with -` | Unresolved: The mutation changes a high-order series correction that the self-complementary identity does not resolve at its rounding tolerance. |
| `src/nome.rs:103:75` | `replace * with /` | Unresolved: The mutation changes a high-order series correction that the self-complementary identity does not resolve at its rounding tolerance. |
| `src/nome.rs:159:15` | `replace < with <=` | Unresolved: The mutation changes the theta-null stopping threshold; the current nome identity does not distinguish the resulting rounded output. |
| `src/nome.rs:159:28` | `replace / with *` | Unresolved: The mutation changes the theta-null stopping threshold; the current nome identity does not distinguish the resulting rounded output. |
| `src/theta.rs:109:63` | `replace * with +` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:109:63` | `replace * with /` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:109:58` | `replace + with -` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:109:58` | `replace + with *` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:135:21` | `replace + with *` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:135:30` | `replace * with +` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:135:30` | `replace * with /` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:139:34` | `replace * with +` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:139:39` | `replace - with +` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:139:39` | `replace - with /` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |
| `src/theta.rs:139:58` | `replace + with -` | Caught: the slow logarithmic-nome test checks success and nonconvergence at the 200-term boundary, including the derivative weight. |

Timeout: `src/jacobi.rs:110:11`, `j -= 1` to `j /= 1`, timed out at five seconds in the selected scan. The reverse loop `while j >= 1` has no iteration limit, and division by one leaves every positive index unchanged; the forward Landen limit does not bound this loop. Production code was not changed.

Production concern: `src/jacobi.rs:106` scales the amplitude before the reverse loop, and lines 112–116 return trigonometric results without checking finiteness. Thus a sufficiently large finite argument can overflow the intermediate amplitude and return `Ok` containing NaNs; the failed exploratory error-status test used `u = f64::MAX / 2` and `m = 4 * f64::EPSILON`. This row does not fix that concern or preserve the exploratory test.

Validation: eight integration regressions and three new private-helper tests pass; their reported durations are 0.00 seconds. The complete `tools/gate.sh` run exits zero and ends with `GATE GREEN`, including no_std host tests and the installed microcontroller target. Only test modules were added to production source files.

Remaining work: distinguish or prove equivalent the ten unresolved rows, then complete the broad before/after mutation scans. No production defect was fixed.
