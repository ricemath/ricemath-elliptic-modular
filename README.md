# ricemath-elliptic-modular

This crate calculates elliptic integrals, Jacobi elliptic functions, Jacobi theta functions and modular functions in Rust.
It is for engineers and scientists.
It uses the arithmetic-geometric mean (AGM), the descending Landen transformation and q-series.
Every function is validated against high-precision reference values.

- `no_std`: disable the default `std` feature.
- No allocation.
- No unsafe code.
- `f32` and `f64` for real and complex arguments.
- All transcendental math uses `libm` through `Float`.

## Install

```sh
cargo add ricemath-elliptic-modular
```

Or put this line in the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-elliptic-modular = "0.1"
```

For `no_std`, add `default-features = false` to the dependency.

## Example

This example calculates K and E at the parameter `m = 1/2` with the AGM.
Then it checks the Legendre relation.
Put the body in a function that returns `Result<(), ricemath_elliptic_modular::Error>`.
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

## What you can compute

- [Compute complete elliptic integrals K and E from parameter m](docs/guide/complete-elliptic-integrals-from-parameter.md).
- [Convert between elliptic nome q and parameter m](docs/guide/elliptic-nome-and-parameter.md).
- [Compute real Jacobi sn, cn, dn and amplitude](docs/guide/real-jacobi-elliptic-functions.md).
- [Compute complex Jacobi sn, cn and dn](docs/guide/complex-jacobi-elliptic-functions.md).
- [Compute Jacobi theta functions from a complex nome](docs/guide/jacobi-theta-functions-from-nome.md).
- [Reduce tau to the modular fundamental domain](docs/guide/reduce-tau-to-fundamental-domain.md).
- [Compute Dedekind eta, Eisenstein series, discriminant and Klein j](docs/guide/modular-functions-from-tau.md).

The [guide index](docs/guide/index.md) has a map: “Which function do I need?”.

## Find a function

The crate root re-exports every function below.
Each function returns `Result<value, Error>`.
All quantities are dimensionless.
Angular arguments and amplitudes are the exception: they are in radians (rad).
The elliptic arguments `u` and `z` use the dimensionless elliptic-integral convention.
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

The theta nome is `q = exp(i π tau)`.
The modular q-series use `exp(2 π i tau)`.
The crate root re-exports `THETA_Q_MAX = 0.6`.
`Complex<T>` has the public fields `re` and `im`.
`Reduced<T>` holds the output of the reduction.
`Float` supports only `f32` and `f64`.
`VERSION` gives the package version.

## Handle errors and choose input types

The root `Error` enum is non-exhaustive.
It implements `Display` and `core::error::Error`.
When you match its variants, add a fallback arm.
All inputs must be finite, and this includes the two components of a complex input.

- `InvalidInput { name, reason }`: NaN, infinity or an invalid domain. K and E reject `m > 1`. The nome and Jacobi functions reject `m` outside [0, 1]. The inverse nome rejects `q` outside [0, 1]. Theta rejects abs(q) >= 1. The reduction and the modular functions reject Im(tau) <= 0.
- `Unsupported { name, reason }`: theta with `0.6 < abs(q) < 1`, or a reduction matrix entry that reaches `2^MANTISSA_DIGITS`. Eta, E4, E6, Δ and j pass on the errors of the reduction.
- `NoValue { reason }`: a pole or a result that is not finite. Examples: K(1), a zero denominator in the complex Jacobi functions, and overflow in the theta or modular functions.
- `NoConvergence { reason }`: an AGM, Landen, reduction, theta or modular iteration does not meet its stop rule within its limit. The rustdoc of each function gives that limit.

Choose the precision with an input suffix, for example `0.5_f32` or `0.5_f64`.
For complex arguments, use `Complex<f32>` or `Complex<f64>`.
A real parameter has the same underlying type.

The default `std` feature is on.
When you disable it, the crate builds as `no_std`.
The crate allocates no memory and forbids unsafe code.

## Check accuracy and validation coverage

The [validation report](docs/validation-report.json) has 1,649 f64 rows (118 error cases) and 1,571 f32 rows (148 error cases).
These counts are the sums over all its entries.
The report gives each component of a tuple separately.
Route O compares with mpmath at 60 digits (400 for qfrom).
Route S cross-checks independent mpmath calculations during fixture generation.
Route X uses scipy.special float64 values where they are available.
Route P checks identities and transformations in Rust tests.
[PLAN.md](PLAN.md#sources-and-validation-routes) describes these routes.
The `worst` value of the report is the measured error divided by `eps * scale`.
It is not a guarantee of relative error.
Each fixture row gives its acceptance factor and scale.
Near m = 1 and odd multiples of K, real cn and dn have larger measured errors.
See [design point C10](PLAN.md#design-points) and the [specifications](spec/).
Run `nice -n 10 tools/gate.sh` to replay the fixtures, check properties, compare the report, and test the default and `no_std` host builds.
The [platforms](docs/platforms.md) document records the target coverage.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathellipticmodular`, `f32` and `f64`).
Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate in `capi/` (stateless, builds without `std`, the same bits as the Rust result).
It uses `unsafe` only at the C boundary.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for Node and browsers, in `f32` and `f64`.
Status: complete, not yet published.
Install it from npm:

```sh
npm install @ricemath/elliptic-modular
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `ellipticmodular`, standard library only, `float32` and `float64`).
Status: complete, not yet published.
Install: `go get ricemath.com/elliptic-modular@latest`.
Documentation: https://pkg.go.dev/ricemath.com/elliptic-modular
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a complete port for Perl (Perl core runtime only, no compiler).
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains an Office.js add-in over the WebAssembly module for Excel.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

- [Excel add-in](docs/excel.md)

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel on 64-bit Windows desktop.
Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The local package `pyrmathellipticmodular` uses ctypes to call the C library in both precisions.
The PyPI package is `pyrmathellipticmodular` (platform wheels with the C library inside); see [docs/python.md](docs/python.md) for setup and a checked example.

The repository of this crate also contains a binding over the C library for MATLAB and Octave, through a MEX gateway.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record each citation with its source, locator and read state.
All citations record `read: none` at this time.
Thus, these citations do not claim that the source text was read.

- NIST Digital Library of Mathematical Functions: chapters 19, 20, 22, 23 and 27 as the specs name them; `locator: missing`, `read: none`.
- Standard AGM, descending Landen, Jacobi addition and imaginary transformations, theta-null formulas and quasi-periodicity, modular reduction, eta product and Eisenstein q-series: named mathematical definitions; source text not read, `locator: missing`, `read: none`.
- mpmath 1.3.0 (BSD-3-Clause): reference values and generator cross-checks only. The function names include ellipk, ellipe, qfrom, mfrom, ellipfun, ellipf, jtheta, kleinj and eta; `read: none`.
- scipy.special 1.16.3 (BSD-3-Clause): ellipk, ellipe and ellipj reference values only; `read: none`.
- NumPy 2.3.5 (BSD-3-Clause): float mirror for fixture tolerance factors. The provenance records this role, not a source-text citation.

For the use of sources, see [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE).
Licence: **MIT OR Apache-2.0**, as Cargo.toml declares; see [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).

Development cycle 2 starts from the cycle 1 close-out (b639f60791f2).
