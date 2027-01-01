# Evidence for the open-findings repair

This audit reads repository implementations and specifications. It adds no outside
formula source and assigns no grade. Earlier report sections describe earlier runs.

## Names and scope (D1.24, D1.25)

The upstream names recorded in PROVENANCE.md and tools/sverif/fresh_points.py map as follows:

| Upstream name | Library name and convention |
|---|---|
| ellipk, ellipe | ellipk, ellipe, parameter m = k squared |
| qfrom(m=...) | nome(m) |
| mfrom(q=...), kfrom(q=...) squared | parameter_from_nome(q) |
| ellipfun(sn/cn/dn) | jacobi_sn/cn/dn, real and complex |
| ellipf | complete::ellipf, amplitude in radians |
| jtheta | theta1 through theta4, q = exp(i pi tau) |
| kleinj | klein_j, multiplied by 1728 |
| eta | dedekind_eta, upper-half-plane tau |
| agm, diff | oracle operations; not additional promised root exports |

PLAN.md specifies the original release. Its later list is historical and disagrees
with the implemented extensions and bindings. A missing root re-export does not
make an item private: src/lib.rs declares complete, eta, jacobi, theta and modular
as public modules. The integration tests import the extensions through those modules.
No export or removal decision is needed to test the existing API. This task does
not rewrite PLAN.md or decide a new release scope. The broader expansion proposals
in docs/sverif/expansion.md are proposals, not new acceptance criteria here.

Command: `cargo test --offline --locked -j 2 --test incomplete --test third_kind
--test jacobi_any_m --test jacobi_inverse --test e2 --test theta_prime --test theta_tau
--test weierstrass --test weierstrass_zeta` (on one line).
Output: 15 tests passed, 0 failed, 0 ignored. These prove public module access and
existing reference/property coverage; they do not prove fresh input disjointness
for all extension reference tables.

## Implementation read (D2.23)

Read src/float.rs, complete.rs, nome.rs, jacobi.rs, jacobi_complex.rs, theta.rs,
modular_group.rs, eta.rs and modular.rs against PLAN.md C1 and C5 through C9.

| Function group | Implementation and bound, with reason |
|---|---|
| Float | Both precision implementations dispatch transcendental operations to libm; Float also requires num_core's MeasuredFloat under the recorded dependency exception. |
| ellipk, ellipe | AGM uses at most 40 steps; convergence compares the mean difference or correction with epsilon times the mean. E accumulates squared corrections without subtracting nearly equal means. The cap bounds failed iteration, not accepted numerical error. |
| nome | Small-m polynomial avoids cancellation in the fourth-root expression; above one half the ratio of complementary AGMs enters exp. |
| parameter_from_nome | Theta-null sums stop below epsilon/8, at most 60 terms. For q >= 0.9, the complementary parameter is below floating-point resolution and the result rounds to one. |
| real Jacobi and amplitude | Descending Landen keeps 30 entries and epsilon-relative corrections. Endpoints use elementary trigonometric/hyperbolic functions. Scalar functions select components of the shared calculation. |
| complex Jacobi | Addition formulas use real calculations at m and 1-m and a shared denominator; zero denominator or nonfinite output gives NoValue. Scalar wrappers select the tuple. |
| theta1 through theta4 | Reduce z by real and imaginary quasi-periods, retain phase/sign, sum exponential terms. Stop when lambda*j*(j-1) reaches (mantissa digits + 4)*ln(2); the 200-term cap bounds iteration. The q cutoff 0.6 avoids series cancellation beyond the original supported regime. |
| reduce_tau | Shift by round(Re tau), invert inside 1-8*epsilon, reconstruct from the matrix using mul_add; the 1000-step cap bounds iteration. Entries at 2^mantissa_digits are Unsupported because integer matrix arithmetic ceases to be exact. |
| dedekind_eta | Reduce tau, multiply the q-product, then restore the square-root automorphy factor and eta root. |
| E4, E6, discriminant, j | Reduced-point series/product with weight factors; j uses the discriminant denominator rather than cancellation between E4 cubed and E6 squared. |

Command: `cargo test --offline --locked -j 2 --test sverif`.
Output before additional fresh points: 40 passed, 0 failed, 0 ignored.
The tests check values and identities; this table records the separate source read.
This is not a formal proof of all truncation bounds.

## Binding documents (D6.1, D6.4)

Read docs/c-api.md, docs/go.md, docs/python.md and docs/wasm.md against the
original-scope Rust usage/error sections and binding implementations. All retain
parameter m, dimensionless nome and tau, radian angles, the q-theta cutoff and
precision conversion conventions. Python explicitly delegates domains to the C
page; wasm delegates status/detail layout there. Go documents standard-library
math rather than Rust libm; its mathematical comparisons use tolerances except
where the shared-input test explicitly requires equal bits. A shared input does
not establish universal Go/Rust bit identity.

Two documentation qualifications matter:

- The C jacobi_am result line says both “no unit” and “radians”; radians is the
  intended angle unit. This sentence is corrected in docs/c-api.md.
- The historical PLAN.md later list and report root-export interpretation are
  stale. Their replacement interpretation is recorded above; PLAN.md is unchanged.

The existing citation audit reads joined bibliography/spec text and preserves
read provenance. This audit reads no external mathematical text and changes no
citation to claim a new direct read.

## Public NoConvergence limitation (D3.9, D3.12)

No public reduction witness is established by this run. reduce_tau rejects
inexact matrices as Unsupported before continuing and uses a 1000-step cap;
the existing error_witnesses_both_types checks the matrix limit and samples two
small imaginary inputs, which is not an exhaustive reachability proof. The
internal agm(1,0) failure is not a public witness: ellipk(1) returns NoValue,
ellipe(1) returns one, and nome(1) returns one before invoking that AGM. The
previous claim that InvalidInput rejected that endpoint was wrong. Neither
absence of a sampled witness nor the private test proves unreachability.

The negative Float doctest also fails for missing trait requirements/members.
It is supported by audit_float_seal_contract, which checks the actual private
supertrait and its two implementations. We withdraw the previous claim that
removing just the seal would make the incomplete impl compile.

## Focused verification results

- `cargo test --offline --locked -j 2 --test sverif`: 40 passed with all 192 generated rows, including the 38 additional real-input points; 0 ignored.
- `cargo test --offline --locked -j 2 --test repo_sverif_audit`: 5 passed, including the finding-disposition, Float-seal and amplitude-unit regressions.
- `cargo test --offline --locked -j 2 --no-default-features --test sverif --test repo_sverif_audit`: the numerical and repository audits pass in no_std mode on the host.
- The nine extension integration test targets listed above: 15 passed.
- C `shared_fresh_inputs_c_equals_core`: 1 passed. Python `test_shared_fresh_input_python_equals_c`: 1 passed. Node wasm replay: 5560 rows with equal bits.
- Go `TestSharedFreshEllipk` and examples: passed with the ricemath_capi tag in both precisions; the same focused selection is also checked with the race detector.
- Fresh generator rerun with the same seed and installed upstream versions: output matches the committed generated table byte for byte. The unchanged fixture MANIFEST check passes for all 7 fixture files.
- Focused Rust clippy with warnings denied, Rust/Go/Python formatting, Python lint, joined parts, specs, bibliography, exact-number, page, user-text and lint-baseline checks pass.

No full gate was run in this session: the factory owns that check. Historical
GATE GREEN statements above do not establish a new gate result for this repair.
