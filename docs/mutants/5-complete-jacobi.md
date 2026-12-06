Previously uncaught: 14; killed: 0; equivalent: 13; production defect exposed: 1.

Locations below give the original report line followed by the current line where it moved.
Production code is unchanged. The requested replacements are replayed with cargo-mutants 27.1.0.

| Location | Mutation | Code fact |
|---|---|---|
| `complete.rs:120`, `ellipe` | `*` → `+` | Both `2 * 2` and `2 + 2` are exactly four in both supported binary types. |
| `complete.rs:131`, `ellipe` | `*` → `/` | The added or omitted AGM steps are redundant: at either cutoff the next arithmetic mean rounds back to `a` and the next squared correction cannot change `s`. |
| `complete.rs:267`, `carlson_rc` | `<` → `<=` | The preceding `y == 0` check rejects both signed zeros before this branch. |
| `complete.rs:315`, `incomplete` | `>` → `>=` | At the only differing input, `m == 0`, the function has already returned `phi`. |
| `complete.rs:493`, `ellippi_incomplete` | `>` → `>=` | At either signed zero for `m`, both expressions for `y` evaluate to exactly one. |
| `complete.rs:498`, `ellippi_incomplete` | `>` → `>=` | At either signed zero for `n`, both expressions for `p` evaluate to exactly one. |
| `jacobi.rs:92` → `91`, `sn_cn_dn_am` | `*` → `/` | Not equivalent: at `u = f64::MAX / 32`, `m = 0.8`, the original takes six steps and overflows its initial phase scaling, while the mutation takes five and avoids that overflow. |
| `jacobi.rs:101` → `97`, `sn_cn_dn_am` | `*` → `+` | Both `2 * 2` and `2 + 2` in the denominator evaluate to exactly four. |
| `jacobi.rs:310` → `307`, `jacobi_sn_cn_dn_any_m` | `>` → `>=` | At `m == 1`, the reciprocal transformation has scale one and swaps the identical `cn` and `dn` endpoints. |
| `jacobi.rs:314` → `311`, `jacobi_sn_cn_dn_any_m` | `<` → `<=` | At either signed zero for `m`, the transformed parameter is zero, the scale is one, and `dn` is exactly one, preserving all three result bits. |
| `modular_group.rs:174` → `205`, `reduce_tau` | `<` → `<=` (column 51) | If `c == 0`, determinant one requires `d` to be nonzero, so equality cannot select another branch. |
| `modular_group.rs:174` → `205`, `reduce_tau` | `<` → `==` (column 51) | With `c == 0`, `d` is one because shifts keep the imaginary part fixed and each inversion strictly increases it, precluding a return to a matrix with `c == 0`. |
| `nome.rs:159`, `parameter_from_nome` | `<` → `<=` | At equality the current terms have already been added, and all subsequent terms are below half an ulp of both rounded sums. |
| `nome.rs:159`, `parameter_from_nome` | `/` → `*` | For `q < 0.9` the next terms after the relaxed stop are below half an ulp of both sums, so extra iterations cannot change either sum. |

The former timeout at `jacobi.rs:110` (`j -= 1` → `j /= 1`) had no decreasing
counter after mutation and could repeat indefinitely for positive `j`; the current
code at lines 106–108 instead uses a finite reversed slice iterator with at most
29 elements, so that mutation is no longer generated. The preceding Landen loop
has checked accesses into arrays of length 30 and returns `NoConvergence` if exhausted.
No production change is needed for this historical timeout.

The first-line counts separate the known production defect from equivalent mutations;
none of the thirteen equivalent changes can be killed by a result assertion.
The additional boundary and quadrature tests preserve observable mathematical behavior.

For E, the stored arithmetic mean is already stable at either cutoff; the
rounded geometric mean can still be an adjacent float, so equality of the
two stored means is not required. Further averaging rounds back to the same
arithmetic mean, and further squared corrections cannot change the rounded sum.

For the nome tail, after iteration n the denominator term is q^(n^2)
and the numerator term is q^(n(n+1)). After the relaxed stop the next
terms are bounded by 8 epsilon times q^(2n+1) and q^(3n+2), respectively.
Split q into intervals where n is the first stopping iteration: the endpoints
are (8 epsilon)^(1/(n-1)^2) and (8 epsilon)^(1/n^2), clipped at 0.9.
Lower bounds for the sums follow from their positive terms at the lower endpoint.
Across these intervals the next denominator addition is less than 0.620 half-ulps
for f32 and 0.163 half-ulps for f64; numerator additions are smaller still.
Rounding in the recurrence is far below the margin to half an ulp.
For the strict-to-inclusive comparison, the smaller epsilon/8 threshold makes
the omitted additions smaller still. At q=0 the function returns before the loop;
at q>=0.9 it returns one before the loop.

The Jacobi defect is in `src/jacobi.rs:105`: `(u * a_prev).scalbn(shift)`
can overflow for finite u, after which the descending sine and asin produce NaN.
A temporary diagnostic asserted that `jacobi_am(f64::MAX / 32.0, 0.8)` was finite
and failed against the original code. The diagnostic was removed rather than
keeping a failing test or encoding NaN as a mathematical reference. Production
code remains untouched, as required by the task. The API currently returns
`Ok(NaN)` for this input rather than a finite amplitude or an error.

Verification: all five tests in `tests/mutants_5_complete_jacobi.rs` pass in
0.01 seconds. The final focused cargo-mutants replay tested exactly the fourteen
requested replacements in 85 seconds: fourteen MISSED, no build failures and no
timeouts. This is consistent with the thirteen equivalence arguments and the
separate production defect; it is not a claim that fourteen mutants were killed.
The focused build and test selection used `--cargo-arg=--test=mutants_5_complete_jacobi`
and an exact fourteen-replacement filter; jobs were limited to two by the repository rule.
The complete four-module sweep has 801 candidates and remains incomplete.
Its additional 20-second automatic timeouts observed so far include
`complete.rs:121:43` (`-` to `+` in `ellipe`) and `complete.rs:151:37`
(`*` to `/` and `*` to `+`) and `complete.rs:155:41` (`==` to `!=` in
`symmetric_series`). The E loop is limited to 40 iterations, and the series
loops traverse fixed arrays of six coefficients; these are bounded even under
those replacements, unlike the historical decrement mutation.

The full gate passed MATLAB after using an outside-checkout temporary directory,
workspace-local lint caches, and disabled Octave history. At the session limit it
had reached Excel linting; its final `GATE GREEN` was not observed. Full-gate and
801-candidate mutation-sweep verification remain incomplete.
