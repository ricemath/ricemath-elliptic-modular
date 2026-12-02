Previously missed: 19; killed by this row: 11; equivalent: 7; unresolved: 1.

The selected cargo-mutants 27.1.0 run tested all 19 listed survivors against
`tests/mutants_4_modular_jacobi.rs`: 11 caught, 8 missed. Seven survivors
are equivalent for the reasons below; the remaining Landen case is unresolved.
The broad scan found 791 candidates; its observed progress was 165 tested,
122 caught, four missed, one timeout and 38 unviable. Full before/after
scans are incomplete; these counts describe the complete selected run.
Production code is unchanged.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `src/jacobi.rs:92:35` | `*` to `/` | Unresolved: increasing the stopping threshold can omit a redundant Landen step, but intermediate scaling overflow prevents a general equivalence claim. |
| `src/jacobi.rs:101:49` | `*` to `+` | Equivalent: both operands are exactly two, so both expressions produce exactly four in both supported types. |
| `src/jacobi.rs:310:10` | `>` to `>=` | Equivalent: the extra case is m=1, where sqrt(m)=1 and the core returns identical cn and dn, so division by one and swapping them preserve every result bit. |
| `src/jacobi.rs:314:17` | `<` to `<=` | Equivalent: at either signed zero the transformed parameter is zero, the argument scale and dn are exactly one, and all divisions preserve the original result bits. |
| `src/modular.rs:327:17` | `-` to `+` | Caught: `real_period_translation_preserves_weierstrass_values` requires an exact large real period to disappear before theta argument scaling loses precision. |
| `src/modular.rs:331:19` | `/` to `*` | Caught: `exact_lattice_points_have_poles_and_sigma_zeros` requires exact dyadic translated lattice points to return NoValue. |
| `src/modular.rs:332:14` | delete `-` | Caught: the exact-lattice test uses nonzero real lattice components whose signed correction determines whether the residual is integral. |
| `src/modular.rs:333:34` | delete `-` | Caught: the exact-lattice test requires the imaginary lattice residual to vanish at nonzero multiples of tau. |
| `src/modular.rs:404:19` | `/` to `*` | Caught: the exact-lattice test requires zeta poles and exact sigma zeros at nonunit imaginary periods. |
| `src/modular.rs:405:14` | delete `-` | Caught: the exact-lattice test checks zeta poles and sigma zeros with nonzero real lattice components. |
| `src/modular.rs:406:9` | delete `-` | Caught: the exact-lattice test checks zeta poles and sigma zeros at nonzero imaginary lattice coordinates. |
| `src/modular_group.rs:174:51` | `<` to `<=` | Equivalent: a determinant-one matrix cannot have c=d=0, so the added equality case is unreachable. |
| `src/modular_group.rs:174:51` | `<` to `==` | Equivalent: c=0 occurs only before inversion, with d=1; after inversion the continued-fraction denominator cannot return to zero. |
| `src/nome.rs:103:70` | `+` to `-` | Caught: `nome_high_order_correction_matches_defining_integrals` resolves the altered rounding against independent defining integrals. |
| `src/nome.rs:103:75` | `*` to `/` | Caught: the defining-integral test detects removal of the high-order correction at a rounding-sensitive interior parameter. |
| `src/nome.rs:159:15` | `<` to `<=` | Equivalent: at equality the next theta-null terms are below half an ulp of sums already at least one, so the extra iteration cannot change either sum. |
| `src/nome.rs:159:28` | `/` to `*` | Equivalent: below the earlier 8-epsilon cutoff the next theta-null terms round away in both sums for q<0.9, and q>=0.9 returns before the loop. |
| `src/theta.rs:451:27` | first `||` to `&&` | Caught: `theta_reports_transformation_overflow` checks the exact transformation-overflow reason, including a reciprocal overflow with finite input. |
| `src/theta.rs:451:47` | second `||` to `&&` | Caught: the overflow test requires transformation failure before nonfinite factors reach the final series. |

For the inverse-nome multiplication mutation, at iteration n the theta3 term
is q^(n*n), its successor has the extra factor q^(2*n+1), and theta2 terms
are smaller. A lower bound for the theta3 sum is
1 + 2q + 2q^4 + 2q^9 (using only terms already present when n>=3).
For n=1,2 the cutoff itself forces q small enough that the next terms vanish.
For n>=3, bounding q by both 0.9 and (8 epsilon)^(1/(n*n))
puts twice the next theta3 term below 0.58 half-ulps in f32 and
0.14 half-ulps in f64; theta2 increments are smaller still.
This leaves a rounding margin even with multiplication rounding.
For the equality mutation the cutoff is another factor of 64 smaller.

The independent nome reference expands the defining complete elliptic integral
as an integrated binomial series in two-component arithmetic, evaluates pi
through the rational Machin identity, and exponentiates by a Taylor series
with argument reduction. It neither calls the implementation under test nor
copies its small-parameter nome series. At m=0.389501 the integral parameters
are below 0.611; 256 terms leave a tail below 1e-55, far below an f64 ulp.

Timeout: `src/jacobi.rs:110:11`, `j -= 1` to `j /= 1`, also timed out
in the broad scan with its automatically selected 20-second test limit.
The reverse `while j >= 1` loop has no iteration cap, and division by one
never changes a positive index; the forward 30-step limit does not protect
this loop. No production fix belongs to this row.

Production concern: `src/jacobi.rs:106` scales a finite amplitude by 2^n
before descent; this can overflow although the final amplitude and elliptic
functions are representable, and lines 112–116 return nonfinite results in Ok.
This existing defect prevents calling the threshold mutant fully equivalent.
No regression here requires the defective nonfinite result as correct behavior.

Validation: five focused tests pass in 0.09 seconds; focused clippy passes.
The first gate passed Rust, no_std host, microcontroller, documentation and C
checks, then stopped at the read-only default staticcheck cache; its rerun
uses XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target. The rerun exits zero
and its last line is `GATE GREEN`, including Go lint, race tests and cross builds. Both broad scans were started;
the first was interrupted after the progress above and the second was interrupted after its passing baseline.
