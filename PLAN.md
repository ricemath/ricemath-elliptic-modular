# PLAN: ricemath-elliptic-modular

Status 2026-12-01: all rows of release 0.1 are done; release 0.1 is ready for the owner to publish.
Nothing is published; `publish = false` remains until the owner's first publish.
Plan source: the owner's `ricemathplan` directory
(domains/disc-discrete-esoteric.md row DISC-3; 04-licensing-and-provenance.md; 14-citations-and-validation.md).

## Scope of release 0.1

Elliptic and modular functions for `f32` and `f64`:

- The complete elliptic integrals `K(m)` and `E(m)` by the AGM, for every finite `m <= 1` (seed).
- The nome `q(m)` and its inverse `m(q)`, for real `m` and `q` in `[0, 1]`.
- The Jacobi elliptic functions `sn`, `cn`, `dn` and the amplitude `am` of a real argument, `m` in
  `[0, 1]`, by the descending Landen (AGM) method.
- `sn`, `cn`, `dn` of a complex argument by the addition formulas (a row after the real row).
- The Jacobi theta functions `theta1` to `theta4` of a complex argument and a complex nome, `|q| <= 0.6`.
- The reduction of `tau` (`Im tau > 0`) to the fundamental domain of `SL(2, Z)` with its matrix and the
  root of unity of eta (seed, public).
- The Dedekind eta function, the Eisenstein series `E4` and `E6`, the modular discriminant and the Klein
  j-invariant of `tau`, through the reduction.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope (2026-11-30):

1. Theta: no modular transformation in 0.1. Above `|q| = 0.6` the function returns `Error::Unsupported`
   (name `"q"`). Reason: the float mirror showed that the reduced series loses up to 16 digits at
   `|q| = 0.95` near the real axis (the value is `1e-20` of its terms), and the transformation of theta for a
   complex `tau` is a row of its own size. A later release adds it and raises the limit.
2. Complex Jacobi functions are in 0.1, as a row after the real row (they use its functions).
3. Weierstrass `p`, `p'`, `g2`, `g3`: later, not in 0.1.
4. The reduction to the fundamental domain is in the seed and public (`reduce_tau`), because two parallel
   rows (eta; E4, E6, Delta and j) use it, and its rule decides the eta root of unity.
5. `K(m)` and `E(m)` take every finite `m <= 1` (also `m < 0`). The Jacobi functions and the nome take `m` in
   `[0, 1]` only; other `m` (the reciprocal and imaginary modulus transformations) are later.
6. Five parallel rows, not six to nine: the scope has five independent parts. A smaller split makes rows that
   edit the same module or copy its private code.
7. One more error variant: `Error::Unsupported` (a valid input that release 0.1 does not compute).

Later, not in 0.1: Weierstrass functions; the modular transformation of theta (`|q| > 0.6`); `m` outside
`[0, 1]` for the Jacobi functions; incomplete elliptic integrals (no plan row names them for this crate);
theta derivatives; `E2`; lattice sums; the Python package (its own repository), calculator pages,
other languages, the platform matrix of the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the functions need (`abs`, `min`, `max`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `sinh`, `cosh`, `tanh`, `asin`, `atan`, `atan2`, `hypot`, `floor`, `round`, `mul_add`, `scalbn`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | `Complex<T>` (public fields `re`, `im`): `+ - * /` (Smith's division), `neg`, `conj`, `scale`, `norm_sqr`, `abs` (`hypot`), `arg` (`atan2`), `exp`, `ln`, `sqrt` (principal), `is_finite`. A real input stays a `T`; a complex input or value is a `Complex<T>`. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (NaN, infinite, outside the domain: `m > 1`, `|q| >= 1`, `Im tau <= 0`), `Unsupported { name, reason }` (valid, but outside what 0.1 computes: theta with `|q| > 0.6`; a reduction matrix that is not exact in the type), `NoValue { reason }` (a pole, `K(1)`, a result above the largest value of the type), `NoConvergence { reason }` (an iteration limit). Inputs are checked first, in the order of the stub docs. Helpers: `crate::error::{check_finite, check_finite_c, check_range, value, value_c}`. |
| C4 | Conventions (the ones of mpmath): the parameter `m = k^2`; the theta functions take the nome `q = exp(i pi tau)` with the principal `q^(1/4) = exp(ln(q) / 4)`; the modular functions take `tau` and use `q = exp(2 pi i tau)` in their series; `j(i) = 1728`; `Delta = eta^24`. |
| C5 | `K(m) = pi / (2 agm(1, sqrt(1 - m)))`; `E = K (1 - sum 2^(n-1) c_n^2)` with `c_{n+1} = c_n^2 / (4 a_{n+1})` (no cancellation). `1 - m` is exact for `m` in `[1/2, 1]`, so the relative accuracy holds up to `m = 1 - 2^-52`. `K(1)`: `NoValue`; `E(1) = 1`. AGM stop: `|a - b| <= EPSILON a`, at most 40 steps. |
| C6 | Nome: for `m <= 1/2` the series in `l = (1 - sqrt k') / (2 (1 + sqrt k'))` (relative accuracy of `q ~ m / 16` for a small `m`); for `m > 1/2` `exp(-pi agm(1, sqrt(1-m)) / agm(1, sqrt m))`. Inverse: `m = 16 q (s2 / s3)^4` with the theta-null sums, `1` for `q >= 0.9`. |
| C7 | Jacobi functions: the descending Landen transformation (`2^n a_n u`, then `phi = (phi + asin(c_j / a_j sin phi)) / 2`), `dn = sqrt(1 - m + m cn^2)`; `m = 1`: `tanh`, `sech`, `atan(sinh u)`. Complex argument: the addition formulas with the real functions at `(x | m)` and `(y | 1 - m)`; a zero denominator is a pole (`NoValue`). |
| C8 | Modular group (`src/modular_group.rs`): the rule of `reduce_tau` (shift by `round(Re t)`, invert while `|t|^2 < 1 - 8 EPSILON`, each iterate computed from the matrix and the input with `fma`, at most 1000 steps, entries below `2^MANTISSA_DIGITS`), the sign rule `c > 0` or (`c = 0`, `d = 1`), and the eta root `r`: `eta(tau') = exp(i pi r / 12) sqrt(c tau + d) eta(tau)`. The modular functions sum their series at `tau'` (`|q| < 0.0044`) and divide by `(c tau + d)^k` (`k` = 4, 6, 12; `j` is invariant). `Delta` comes from the product `q prod (1 - q^n)^24`, not from `E4^3 - E6^2` (cancellation). |
| C9 | Theta (`src/theta.rs`): reduce `z` by the quasi-period `pi tau` (`k = round(Im z / ln(1/|q|))`) and the period `pi`, sum the series with one complex `exp` per term, stop by the bound `ln(1/|q|) j (j - 1) >= (MANTISSA_DIGITS + 4) ln 2`, multiply by the factor `q^(-k^2) exp(-2ikw)` and the sign. `|q| <= 0.6` (C3). |
| C10 | Accuracy. Each fixture row holds its bound `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`; `|.|` is the modulus for a complex value). `scale`: `|o|` for `K`, `E`, the nome and its inverse (the inputs are exact); `|o| + |u| |f'(u)|` for the real Jacobi functions, `|o| + |z| |f'(z)|` for the complex ones, `|o| + |z| |d/dz| + |ln q| |d/d ln q|` for theta, `|o| + |tau| |d/d tau|` for the modular functions (the change of the value when the argument changes by a relative eps; the derivatives are computed by mpmath). `k` per function and value of the second input: the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy), at least 16. In the f64 file 1346 of 1492 value rows have `k = 16` (f32: 1282 of 1384, largest 256); the largest `k` is `2^17` for `cn` and `dn` at `m = 1 - 1e-12` (the absolute rounding of `cos(phi)` near `phi = pi/2` when `cn` is about `1e-6`). Measured in the seed with the crate code: see `docs/validation-report.json` (report row). |
| C11 | One public module per row (`nome`, `jacobi`, `jacobi_complex`, `theta`, `modular`, `eta`), declared in the seed. A stub holds only its doc (row, signatures, spec names, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The formulas are the standard ones
(the AGM, the descending Landen transformation, the addition formulas, the theta series and their
quasi-periodicity, the q-series of the Eisenstein series, the eta product and its transformation). Each spec
cites them and DLMF chapters 19 to 23 with `read: none` and no locator (not yet checked at the source). No mpmath code was read or copied.

| Route | What | Where |
|---|---|---|
| O | mpmath 1.3.0 at 60 digits: `ellipk`, `ellipe`, `qfrom` (400 digits), `mfrom`, `ellipfun`, `jtheta`, `kleinj`, `eta`; the divisor series of E4 and E6 at the reduced point; the reduction rule on exact values | `tools/oracle/oracle.py`, the `o` columns |
| S | An independent second calculation in mpmath (generator only; the run stops when O and S differ by more than `1e-35` of the scale; largest: `8.5e-39`): the AGM at 100 digits; the theta-null sums; the identities `sn^2 + cn^2 = 1`, `dn^2 + m sn^2 = 1`, `F(am | m) = u`; the addition formulas; the theta series with no reduction at 120 digits; the theta-null forms of E4 and E6; `(E4^3 - E6^2) / 1728`; the eta product with the root of the reduction | the generator only |
| X | `scipy.special` 1.16.3 in float64: `ellipk`, `ellipe`, `ellipj` (a coarse check; an `x` farther than `1e-9` of the scale from `o` is dropped: 20 of 1605 f64 rows) | the `x` column |
| P | Properties in the test files: the Legendre relation, the Jacobi identity of theta, `j(i) = 1728`, `j(rho) = 0`, `sn^2 + cn^2 = 1`, the transformations under `tau + 1` and `-1/tau`, inverse pairs | the test files |

There is no independent elliptic-function package in Rust or Python other than mpmath and scipy on the
machine where the fixtures were made; the routes O and X share no code with the crate.

Hard cases in the fixtures: `m` = 1e-300 and `1 - 2^-52` and `-1e15`; `q` = 1e-300 and near 0.9; `u` up to
1e4 and `u = K`, `3K`; `m = 1 - 1e-12`; complex `z` near the pole `i K(1 - m)`; theta with `|q| = 0.6`,
negative, imaginary and complex `q`, `Re z = 1e5`, `Im z = 12`, values above the largest f32; `tau` = `i`,
`rho`, `Im tau` = 1e-5 and 1e-3, `Re tau = 1e6`, `Im tau = 40`; bad inputs of every kind.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from the condition of the problem and from a float mirror of the stated method in the
generator, not from the code of the row. If a row cannot meet a tolerance with the stated method, the author
does not change the fixture and writes in the commit message: the function, the fixture rows (inputs, value),
the largest measured error in units of the fixture bound, and the method used. The owner then decides on a new
generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `Complex`, `complete`, `modular_group`, oracle, fixtures, stubs, specs, gate | - |
| NOME-AND-INVERSE | `nome`: `nome`, `parameter_from_nome` | - |
| JACOBI-REAL | `jacobi`: `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn`, `jacobi_am` | - |
| THETA-FUNCTIONS | `theta`: `theta1` to `theta4`, `THETA_Q_MAX` | - |
| EISENSTEIN-DISCRIMINANT-AND-J | `modular`: `eisenstein_e4`, `eisenstein_e6`, `modular_discriminant`, `klein_j` | - |
| DEDEKIND-ETA | `eta`: `dedekind_eta` | - |
| JACOBI-COMPLEX | `jacobi_complex`: 4 functions | JACOBI-REAL |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/` (stateless): C functions for the 27 functions named in the rows and `automorphy_factor` in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| ELLIPTIC-WASM-1 to -5 | WebAssembly module, private JavaScript wrapper and types, native-bit fixture replay, gate-checked Node example and docs/wasm.md (not published) | C-LIBRARY-1 to -7 |
| ELLIPTIC-PYTHON-1 to -4 | Local Python ctypes package, f64 and f32 wrappers, equal-bit fixture replay, thread checks, checked example and docs/python.md (not published, no wheel) | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec files and creates its own test file, so the five
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses numpy (the C library of the host for `sin`, `exp` and others), the crate uses `libm`; the factor 4
  covers the difference (the seed functions reach the same errors as the mirror).
- `cn` and `dn` near `m = 1` at `u` near an odd multiple of `K` have `k = 2^17` (C10). A method with a
  better `cn` there (for example the ascending Landen transformation) is later.
- No comparison with a second elliptic-function package (none installed besides mpmath and scipy; nothing
  downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
