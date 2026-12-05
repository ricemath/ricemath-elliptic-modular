# ricemath-elliptic-modular

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-05 03:11:25 UTC
Development branch: `dev-001`
Commits main..dev-001: 82
Commits to the 500 close: 418

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 82 | 1 | 0 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `ELLIPTIC-PYTHON-4-THREADS-DOCUMENT-EXAMPLE-AND-README`
- `ELLIPTIC-XLL-2-UDFS-COMPLETE-JACOBI-AND-REPLAY`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Compute elliptic integrals, Jacobi elliptic and theta functions, and modular functions in Rust for engineers and scientists using the arithmetic-geometric mean (AGM), descending Landen transformation, and q-series.

## What you can compute

- [Compute complete elliptic integrals K and E from parameter m](docs/guide/complete-elliptic-integrals-from-parameter.md).
- [Convert between elliptic nome q and parameter m](docs/guide/elliptic-nome-and-parameter.md).
- [Compute real Jacobi sn, cn, dn and amplitude](docs/guide/real-jacobi-elliptic-functions.md).
- [Compute complex Jacobi sn, cn and dn](docs/guide/complex-jacobi-elliptic-functions.md).
- [Compute Jacobi theta functions from a complex nome](docs/guide/jacobi-theta-functions-from-nome.md).
- [Reduce tau to the modular fundamental domain](docs/guide/reduce-tau-to-fundamental-domain.md).
- [Compute Dedekind eta, Eisenstein series, discriminant and Klein j](docs/guide/modular-functions-from-tau.md).

[Browse the guide index and “Which function do I need?” map](docs/guide/index.md).

## Install and compute complete elliptic integrals

The package version is `0.1.0`. It is not published; `publish = false` remains set.
For a local checkout, put this dependency in your application's `Cargo.toml`:

```toml
[dependencies]
ricemath-elliptic-modular = { path = "../ricemath-elliptic-modular" }
```

Adjust the path to your checkout. After publication, the version dependency is
`ricemath-elliptic-modular = "0.1.0"`.

This quick start computes K and E at parameter `m = 1/2` by the AGM and checks the Legendre relation.
Run the body inside a function returning `Result<(), ricemath_elliptic_modular::Error>`.
The same body runs in `tests/doc_examples.rs::readme_quick_start_block_1`.

```rust
use ricemath_elliptic_modular::{ellipe, ellipk};
let m = 0.5_f64;
let k = ellipk(m)?;
let e = ellipe(m)?;
let complementary_k = ellipk(1.0 - m)?;
let complementary_e = ellipe(1.0 - m)?;
let legendre = e * complementary_k + complementary_e * k - k * complementary_k;
assert!(k.is_finite());
assert!(e.is_finite());
assert!((legendre - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
```

## Find a function

Every function below is re-exported from `ricemath_elliptic_modular` and returns `Result<value, Error>`.
All quantities are dimensionless, except angular arguments and amplitudes expressed in radians (rad).
Elliptic arguments `u` and `z` use the dimensionless elliptic-integral convention.
The parameter is **`m = k²`**, where `k` is the modulus.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `ellipk` | Complete first-kind integral K (dimensionless) | `m` (dimensionless) | AGM; finite `m <= 1`; pole at `m = 1`. |
| `ellipe` | Complete second-kind integral E (dimensionless) | `m` (dimensionless) | AGM; finite `m <= 1`; E(1) = 1. |
| `nome` | Elliptic nome q (dimensionless) | `m` (dimensionless) | `m` in [0, 1]; q = exp(-π K(1-m)/K(m)), with endpoint limits. |
| `parameter_from_nome` | Parameter m (dimensionless) | Real `q` (dimensionless) | `q` in [0, 1]; `q >= 0.9` rounds to m = 1. |
| `jacobi_sn_cn_dn` | Tuple (sn, cn, dn), each dimensionless | `u`, `m` (dimensionless) | Descending Landen; finite `u`, `m` in [0, 1]. |
| `jacobi_sn` | Jacobi sn (dimensionless) | `u`, `m` (dimensionless) | Elliptic sine; same domain as tuple. |
| `jacobi_cn` | Jacobi cn (dimensionless) | `u`, `m` (dimensionless) | Elliptic cosine; same domain as tuple. |
| `jacobi_dn` | Jacobi dn (dimensionless) | `u`, `m` (dimensionless) | Delta amplitude; same domain as tuple. |
| `jacobi_am` | Continuous Jacobi amplitude (rad) | `u`, `m` (dimensionless) | Inverse of F(amplitude, m); same real domain. |
| `jacobi_sn_cn_dn_complex` | Complex tuple (sn, cn, dn), each dimensionless | Complex `z`, real `m` (dimensionless) | Addition formulas; finite `z`, `m` in [0, 1]. |
| `jacobi_sn_complex` | Complex Jacobi sn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| `jacobi_cn_complex` | Complex Jacobi cn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| `jacobi_dn_complex` | Complex Jacobi dn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| `theta1` | Complex Jacobi θ₁ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Theta series; finite inputs, abs(q) <= THETA_Q_MAX. |
| `theta2` | Complex Jacobi θ₂ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Principal q^(1/4); same theta domain. |
| `theta3` | Complex Jacobi θ₃ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Same theta domain. |
| `theta4` | Complex Jacobi θ₄ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Same theta domain. |
| `reduce_tau` | Reduced tau, integer matrix and eta-root index (dimensionless) | Complex `tau` (dimensionless) | Fundamental domain of SL(2, Z); Im(tau) > 0. |
| `dedekind_eta` | Complex Dedekind η (dimensionless) | Complex `tau` (dimensionless) | Eta product after reduction; Im(tau) > 0. |
| `eisenstein_e4` | Complex normalized Eisenstein E4 (dimensionless) | Complex `tau` (dimensionless) | Weight 4 q-series after reduction; Im(tau) > 0. |
| `eisenstein_e6` | Complex normalized Eisenstein E6 (dimensionless) | Complex `tau` (dimensionless) | Weight 6 q-series after reduction; Im(tau) > 0. |
| `modular_discriminant` | Complex modular Δ = η²⁴ (dimensionless) | Complex `tau` (dimensionless) | q product after reduction; Im(tau) > 0. |
| `klein_j` | Complex Klein j (dimensionless) | Complex `tau` (dimensionless) | E4³/Δ; j(i) = 1728, not the normalization j/1728. |

The theta nome is `q = exp(i π tau)`; modular q-series use `exp(2 π i tau)`.
`THETA_Q_MAX = 0.6` is re-exported at the root.
`Complex<T>` has public `re` and `im` fields; `Reduced<T>` holds the reduction output.
`Float` supports only `f32` and `f64`; `VERSION` gives the package version.

## Handle errors and choose input types

The non-exhaustive root `Error` enum implements `Display` and `core::error::Error`.
Match its variants with a fallback arm. All inputs must be finite, including both complex components.

- `InvalidInput { name, reason }`: NaN, infinity or an invalid domain. K and E reject `m > 1`; nome and Jacobi reject `m` outside [0, 1]; inverse nome rejects `q` outside [0, 1]. Theta rejects abs(q) >= 1; reduction and modular functions reject Im(tau) <= 0.
- `Unsupported { name, reason }`: theta with `0.6 < abs(q) < 1`, or a reduction matrix entry reaching `2^MANTISSA_DIGITS`. Eta, E4, E6, Δ and j propagate reduction errors.
- `NoValue { reason }`: a pole or a non-finite computed result. Examples include K(1), a zero denominator in complex Jacobi functions, and overflow in theta or modular functions.
- `NoConvergence { reason }`: an AGM, Landen, reduction, theta or modular iteration fails its stop rule within its limit. See the function's rustdoc for that limit.

Choose the precision with an input suffix such as `0.5_f32` or `0.5_f64`.
Use `Complex<f32>` or `Complex<f64>` for complex arguments; a real parameter has the same underlying type.

For `no_std`, add `default-features = false` to the dependency above.
The crate allocates nothing and forbids unsafe code. All transcendental math uses `libm` through `Float`.
The default `std` feature is enabled; disabling it builds `no_std`.

## Check accuracy and validation coverage

[Validation report](docs/validation-report.json): 1,649 f64 rows (118 error cases) and 1,571 f32 rows (148 error cases), summed across its entries; tuple components are reported separately.
Route O compares with mpmath at 60 digits (400 for qfrom); route S cross-checks independent mpmath calculations during fixture generation.
Route X uses scipy.special float64 values where available; route P checks identities and transformations in Rust tests; these routes are described in [PLAN.md](PLAN.md#sources-and-validation-routes).
The report's `worst` is measured error divided by `eps * scale`, not a relative error guarantee; each fixture row supplies its acceptance factor and scale.
Near m = 1 and odd multiples of K, real cn and dn have larger measured errors; see [design point C10](PLAN.md#design-points) and [specifications](spec/).
Run `nice -n 10 tools/gate.sh` to replay fixtures, check properties, compare the report, and test default and no_std host builds; target coverage is recorded in [platforms](docs/platforms.md).

## C library

The C library `capi/` gives C the functions listed in [docs/c-api.md](docs/c-api.md), with the bits of the Rust result.
It is stateless and builds without `std`; it uses `unsafe` only at the C boundary, while the Rust crate has no unsafe code.
It is not published.

A pure Go port of every function is in `go/` (package `ellipticmodular`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
A pure-Perl port is in `perl/` (Perl core runtime only, no compiler); see [docs/perl.md](docs/perl.md).
- MATLAB/Octave functions call the C library through a MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and its JavaScript wrapper expose the Rust functions in both precisions to Node and browsers.
The package is private and not published; build and run it from a local checkout as described in [docs/wasm.md](docs/wasm.md).

## Python

The local package `ricemath_elliptic_modular` uses ctypes to call the C library in both precisions.
It is not published and has no wheel; see [docs/python.md](docs/python.md) for setup and a checked example.

## Check citations and licence

The [specifications](spec/) record every citation with its source, locator and read state.
All currently record `read: none`: these citations do not claim that source text was read.

- NIST Digital Library of Mathematical Functions: chapters 19, 20, 22, 23 and 27 as named in the specs; `locator: missing`, `read: none`.
- Standard AGM, descending Landen, Jacobi addition and imaginary transformations, theta-null formulas and quasi-periodicity, modular reduction, eta product and Eisenstein q-series: named mathematical definitions; source text not read, `locator: missing`, `read: none`.
- mpmath 1.3.0 (BSD-3-Clause): reference values and generator cross-checks only; function-name references include ellipk, ellipe, qfrom, mfrom, ellipfun, ellipf, jtheta, kleinj and eta; `read: none`.
- scipy.special 1.16.3 (BSD-3-Clause): ellipk, ellipe and ellipj reference values only; `read: none`.
- NumPy 2.3.5 (BSD-3-Clause): float mirror for fixture tolerance factors; provenance records this role rather than a source-text citation.

See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) for source use.
Licence: **MIT OR Apache-2.0**, as declared in Cargo.toml; see [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).
