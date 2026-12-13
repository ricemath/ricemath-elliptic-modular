# ricemath-elliptic-modular

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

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

Rust 1.85 or later is required. This crate uses edition 2024.
It supports `std` and `no_std` targets where `libm` builds.
Host tests cover both modes.
Release checks include Linux, macOS, Windows, embedded and WebAssembly targets.
See [platform coverage](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/platforms.md) for the checks and limits.
Import a function with `use ricemath_elliptic_modular::ellipk;`.

## Quick start

This complete program calculates K and E at `m = 1/2`.
It checks the Legendre relation, an identity between K and E.

```rust
use ricemath_elliptic_modular::{ellipe, ellipk, Error};

fn main() -> Result<(), Error> {
    let m = 0.5_f64;
    let k = ellipk(m)?;
    let e = ellipe(m)?;
    let complementary_k = ellipk(1.0 - m)?;
    let complementary_e = ellipe(1.0 - m)?;
    let legendre = e * complementary_k + complementary_e * k - k * complementary_k;
    assert!(k.is_finite());
    assert!(e.is_finite());
    assert!((legendre - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
    println!("K={k:.12}, E={e:.12}");
    Ok(())
}
```

```output
K=1.854074677301, E=1.350643881048
```

This complete program handles a pole: a point with an infinite value.
K has a pole at `m = 1`.

```rust
use ricemath_elliptic_modular::{ellipk, Error};

fn main() -> Result<(), Error> {
    match ellipk(1.0_f64) {
        Err(error) => println!("{error}"),
        Ok(value) => println!("K={value}"),
    }
    Ok(())
}
```

```output
no value: K(1) is infinite
```

## Functions

The crate root re-exports every function below.
Each function returns `Result<value, Error>`.
All quantities are dimensionless.
Angular arguments and amplitudes are the exception: they are in radians (rad).
The elliptic arguments `u` and `z` use the dimensionless elliptic-integral convention.
The parameter is **`m = k²`**, where `k` is the modulus.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`ellipk`](#ellipk) | Complete first-kind integral K (dimensionless) | `m` (dimensionless) | AGM; finite `m <= 1`; pole at `m = 1`. |
| [`ellipe`](#ellipe) | Complete second-kind integral E (dimensionless) | `m` (dimensionless) | AGM; finite `m <= 1`; E(1) = 1. |
| [`nome`](#nome) | Elliptic nome q (dimensionless) | `m` (dimensionless) | `m` in [0, 1]; q = exp(-π K(1-m)/K(m)), with endpoint limits. |
| [`parameter_from_nome`](#parameter_from_nome) | Parameter m (dimensionless) | Real `q` (dimensionless) | `q` in [0, 1]; `q >= 0.9` rounds to m = 1. |
| [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) | Tuple (sn, cn, dn), each dimensionless | `u`, `m` (dimensionless) | Descending Landen; finite `u`, `m` in [0, 1]. |
| [`jacobi_sn`](#jacobi_sn) | Jacobi sn (dimensionless) | `u`, `m` (dimensionless) | Elliptic sine; same domain as tuple. |
| [`jacobi_cn`](#jacobi_cn) | Jacobi cn (dimensionless) | `u`, `m` (dimensionless) | Elliptic cosine; same domain as tuple. |
| [`jacobi_dn`](#jacobi_dn) | Jacobi dn (dimensionless) | `u`, `m` (dimensionless) | Delta amplitude; same domain as tuple. |
| [`jacobi_am`](#jacobi_am) | Continuous Jacobi amplitude (rad) | `u`, `m` (dimensionless) | Inverse of F(amplitude, m); same real domain. |
| [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) | Complex tuple (sn, cn, dn), each dimensionless | Complex `z`, real `m` (dimensionless) | Addition formulas; finite `z`, `m` in [0, 1]. |
| [`jacobi_sn_complex`](#jacobi_sn_complex) | Complex Jacobi sn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| [`jacobi_cn_complex`](#jacobi_cn_complex) | Complex Jacobi cn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| [`jacobi_dn_complex`](#jacobi_dn_complex) | Complex Jacobi dn (dimensionless) | Complex `z`, real `m` (dimensionless) | Same domain as complex tuple; poles give NoValue. |
| [`theta1`](#theta1) | Complex Jacobi θ₁ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Theta series; finite inputs, abs(q) <= THETA_Q_MAX. |
| [`theta2`](#theta2) | Complex Jacobi θ₂ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Principal q^(1/4); same theta domain. |
| [`theta3`](#theta3) | Complex Jacobi θ₃ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Same theta domain. |
| [`theta4`](#theta4) | Complex Jacobi θ₄ (dimensionless) | Complex `z` (rad), complex `q` (dimensionless) | Same theta domain. |
| [`reduce_tau`](#reduce_tau) | Reduced tau, integer matrix and eta-root index (dimensionless) | Complex `tau` (dimensionless) | Fundamental domain of SL(2, Z); Im(tau) > 0. |
| [`dedekind_eta`](#dedekind_eta) | Complex Dedekind η (dimensionless) | Complex `tau` (dimensionless) | Eta product after reduction; Im(tau) > 0. |
| [`eisenstein_e4`](#eisenstein_e4) | Complex normalized Eisenstein E4 (dimensionless) | Complex `tau` (dimensionless) | Weight 4 q-series after reduction; Im(tau) > 0. |
| [`eisenstein_e6`](#eisenstein_e6) | Complex normalized Eisenstein E6 (dimensionless) | Complex `tau` (dimensionless) | Weight 6 q-series after reduction; Im(tau) > 0. |
| [`modular_discriminant`](#modular_discriminant) | Complex modular Δ = η²⁴ (dimensionless) | Complex `tau` (dimensionless) | q product after reduction; Im(tau) > 0. |
| [`klein_j`](#klein_j) | Complex Klein j (dimensionless) | Complex `tau` (dimensionless) | E4³/Δ; j(i) = 1728, not the normalization j/1728. |

The [`Reduced::automorphy_factor`](#reducedautomorphy_factor) method gives the factor of a reduction.

- [Compute complete elliptic integrals K and E from parameter m](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/complete-elliptic-integrals-from-parameter.md).
- [Convert between elliptic nome q and parameter m](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/elliptic-nome-and-parameter.md).
- [Compute real Jacobi sn, cn, dn and amplitude](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/real-jacobi-elliptic-functions.md).
- [Compute complex Jacobi sn, cn and dn](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/complex-jacobi-elliptic-functions.md).
- [Compute Jacobi theta functions from a complex nome](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/jacobi-theta-functions-from-nome.md).
- [Reduce tau to the modular fundamental domain](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/reduce-tau-to-fundamental-domain.md).
- [Compute Dedekind eta, Eisenstein series, discriminant and Klein j](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/modular-functions-from-tau.md).

The [guide index](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/index.md) has a map: “Which function do I need?”.

- **Parameter `m`:** A number that sets the shape of an ellipse or of a pendulum swing. Most functions need `m` from 0 to 1.
- **Elliptic integral:** A number that measures the length of an arc of an ellipse.
- **Jacobi function:** A function like sine or cosine, but for an ellipse. The names are sn, cn and dn.
- **Amplitude:** The angle, in radians, that goes with a Jacobi function.
- **Complex number:** A number with two parts: a real part and an imaginary part.
- **Nome `q`:** A small number that goes with `m`. Theta functions take it as input.
- **Theta function:** A sum of many terms that repeats in two ways. It is the base of the Jacobi functions.
- **`tau`:** A complex number with an imaginary part above 0. Modular functions take it as input.
- **Modular function:** A function of `tau` that stays the same, or changes in a known way, when `tau` moves by a modular step.
- **Fundamental domain:** A small region of the upper half plane. Each `tau` has a partner point there.
- **Dedekind eta:** A function of `tau` that is the base of the discriminant.
- **Eisenstein series:** A sum over a lattice (a grid of points). E4 and E6 are the two that this library gives.
- **Discriminant:** A number that is zero only when a lattice is not valid. It is not zero in the upper half plane.
- **Klein j-invariant:** A number that tells the shape of a lattice. Two lattices of the same shape have the same j.
- **Radian:** A unit of angle. A half turn is pi radians.
- **AGM:** The arithmetic-geometric mean: a way to find a number by averaging two numbers again and again.
- **`Result`:** The Rust type that holds a value or an error. Every function here returns it.

The theta nome is `q = exp(i π tau)`.
The modular series use `exp(2 π i tau)`.
A q-series is a sum of powers of the nome.
`THETA_Q_MAX = 0.6` is the theta nome limit.
Each signature uses `T` for either `f32` or `f64`.
All free functions are at the crate root and in their modules.

### ellipk

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:**

```text
pub fn ellipk<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | Parameter m = k² | Finite; m <= 1 |

**Result:** `T`, no unit. A real number greater than 0. It is pi/2 when `m` is 0.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the AGM exceeds 40 steps. Try less extreme inputs.
- `NoValue` also occurs at `m = 1`. Choose `m < 1` for a finite K.

`Error` is a non-exhaustive enum. Its fields are described here at its first use.

| Variant | Fields | Meaning |
|---|---|---|
| `InvalidInput` | `name: &'static str`, `reason: &'static str` | Input name and cause. |
| `Unsupported` | `name: &'static str`, `reason: &'static str` | Input name and unsupported case. |
| `NoValue` | `reason: &'static str` | Cause of the missing finite result. |
| `NoConvergence` | `reason: &'static str` | Iteration that failed to stop. |

**Example:**

```rust
use ricemath_elliptic_modular::{ellipk, Error};

fn main() -> Result<(), Error> {
    let value = ellipk(0.5_f64)?;
    println!("{value:?}");
    Ok(())
}
```

```output
1.8540746773013717
```

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### ellipe

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:**

```text
pub fn ellipe<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | Parameter m = k² | Finite; m <= 1 |

**Result:** `T`, no unit. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the AGM exceeds 40 steps. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{ellipe, Error};

fn main() -> Result<(), Error> {
    let value = ellipe(0.5_f64)?;
    println!("{value:?}");
    Ok(())
}
```

```output
1.3506438810476753
```

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### nome

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:**

```text
pub fn nome<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | Parameter m = k² | 0 <= m <= 1 |

**Result:** `T`, no unit. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the AGM exceeds 40 steps. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{nome, Error};

fn main() -> Result<(), Error> {
    let value = nome(0.5_f64)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.04321391826377225
```

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### parameter_from_nome

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:**

```text
pub fn parameter_from_nome<T: Float>(q: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | none | Real nome | 0 <= q <= 1 |

**Result:** `T`, no unit. A real number `m` from 0 to 1. At `q >= 0.9`, m rounds to 1 in both types. A round trip can lose information.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the theta sums exceed 60 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{parameter_from_nome, Error};

fn main() -> Result<(), Error> {
    let value = parameter_from_nome(0.04_f64)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.473428051495714
```

**Method:** It uses the ratio of theta-null series, with the fourth-root factor removed.

### jacobi_sn_cn_dn

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:**

```text
pub fn jacobi_sn_cn_dn<T: Float>(u: T, m: T) -> Result<(T, T, T), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | Elliptic argument | Finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `(T, T, T)`, no unit: Three real numbers: sn, cn and dn.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_sn_cn_dn, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_sn_cn_dn(1.0_f64, 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
(0.803001824895644, 0.5959765676721406, 0.8231610016315962)
```

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### jacobi_sn

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:**

```text
pub fn jacobi_sn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | Elliptic argument | Finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `T`, no unit: A real number from -1 to 1.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_sn, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_sn(1.0_f64, 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.803001824895644
```

**Method:** It uses the descending Landen transformation.

### jacobi_cn

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:**

```text
pub fn jacobi_cn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | Elliptic argument | Finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `T`, no unit: A real number from -1 to 1.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_cn, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_cn(1.0_f64, 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.5959765676721406
```

**Method:** It uses the descending Landen transformation.

### jacobi_dn

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:**

```text
pub fn jacobi_dn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | Elliptic argument | Finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `T`, no unit: A real number. It is never less than the square root of 1 - `m`.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_dn, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_dn(1.0_f64, 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.8231610016315962
```

**Method:** It uses the descending Landen transformation.

### jacobi_am

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:**

```text
pub fn jacobi_am<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | Elliptic argument | Finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `T`, radians: A real number, in radians.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_am, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_am(1.0_f64, 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
0.932315079883854
```

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### jacobi_sn_cn_dn_complex

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:**

```text
pub fn jacobi_sn_cn_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<(Complex<T>, Complex<T>, Complex<T>), Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | none | Elliptic argument | Both parts finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `(Complex<T>, Complex<T>, Complex<T>)`, no unit: Three complex numbers: sn, cn and dn.

`Complex<T>` stores a complex number. Use `Complex::new(re, im)` to build it.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `re` | `T` | Same as the value | Real part. |
| `im` | `T` | Same as the value | Imaginary part. |

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoValue` also occurs at a zero addition denominator. Move `z` away from the pole. All three computed values must be finite, even for a single-value call.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_sn_cn_dn_complex, Complex, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_sn_cn_dn_complex(Complex::new(1.0_f64, 0.5), 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
(Complex { re: 0.8910001964631103, im: 0.23975448988302495 }, Complex { re: 0.618715785325609, im: -0.34526563351905837 }, Complex { re: 0.8058343797070457, im: -0.13254665162483403 })
```

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### jacobi_sn_complex

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:**

```text
pub fn jacobi_sn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | none | Elliptic argument | Both parts finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `Complex<T>`, no unit: A complex number.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoValue` also occurs at a zero addition denominator. Move `z` away from the pole. All three computed values must be finite, even for a single-value call.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_sn_complex, Complex, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_sn_complex(Complex::new(1.0_f64, 0.5), 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.8910001964631103, im: 0.23975448988302495 }
```

**Method:** It takes sn from the joined complex values.

### jacobi_cn_complex

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:**

```text
pub fn jacobi_cn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | none | Elliptic argument | Both parts finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `Complex<T>`, no unit: A complex number.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoValue` also occurs at a zero addition denominator. Move `z` away from the pole. All three computed values must be finite, even for a single-value call.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_cn_complex, Complex, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_cn_complex(Complex::new(1.0_f64, 0.5), 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.618715785325609, im: -0.34526563351905837 }
```

**Method:** It takes cn from the joined complex values.

### jacobi_dn_complex

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:**

```text
pub fn jacobi_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | none | Elliptic argument | Both parts finite |
| `m` | `T` | none | Real parameter m = k² | 0 <= m <= 1 |

**Result:** `Complex<T>`, no unit: A complex number.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `NoConvergence`: a Landen iteration reaches its 30-entry limit. Try less extreme inputs.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoValue` also occurs at a zero addition denominator. Move `z` away from the pole. All three computed values must be finite, even for a single-value call.

**Example:**

```rust
use ricemath_elliptic_modular::{jacobi_dn_complex, Complex, Error};

fn main() -> Result<(), Error> {
    let value = jacobi_dn_complex(Complex::new(1.0_f64, 0.5), 0.5)?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.8058343797070457, im: -0.13254665162483403 }
```

**Method:** It takes dn from the joined complex values.

### theta1

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:**

```text
pub fn theta1<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | rad | Angle | Both parts finite |
| `q` | `Complex<T>` | none | Nome exp(i π tau) | Both parts finite; abs(q) <= 0.6 |

**Result:** `Complex<T>`, no unit: the theta value. Where needed, the fourth root of q is the principal root `exp(ln(q)/4)`.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `InvalidInput` includes `abs(q) >= 1`. Supply a nome with size at most 0.6.
- `Unsupported`: `0.6 < abs(q) < 1`. Choose a nome with size at most `THETA_Q_MAX`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the series exceeds 200 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{theta1, Complex, Error};

fn main() -> Result<(), Error> {
    let value = theta1(Complex::new(0.5_f64, 0.0), Complex::new(0.3, 0.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.5773940463248445, im: 0.0 }
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta2

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:**

```text
pub fn theta2<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | rad | Angle | Both parts finite |
| `q` | `Complex<T>` | none | Nome exp(i π tau) | Both parts finite; abs(q) <= 0.6 |

**Result:** `Complex<T>`, no unit: the theta value. Where needed, the fourth root of q is the principal root `exp(ln(q)/4)`.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `InvalidInput` includes `abs(q) >= 1`. Supply a nome with size at most 0.6.
- `Unsupported`: `0.6 < abs(q) < 1`. Choose a nome with size at most `THETA_Q_MAX`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the series exceeds 200 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{theta2, Complex, Error};

fn main() -> Result<(), Error> {
    let value = theta2(Complex::new(0.5_f64, 0.0), Complex::new(0.3, 0.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 1.3075255735032947, im: 0.0 }
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta3

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:**

```text
pub fn theta3<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | rad | Angle | Both parts finite |
| `q` | `Complex<T>` | none | Nome exp(i π tau) | Both parts finite; abs(q) <= 0.6 |

**Result:** `Complex<T>`, no unit: the theta value. Where needed, the fourth root of q is the principal root `exp(ln(q)/4)`.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `InvalidInput` includes `abs(q) >= 1`. Supply a nome with size at most 0.6.
- `Unsupported`: `0.6 < abs(q) < 1`. Choose a nome with size at most `THETA_Q_MAX`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the series exceeds 200 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{theta3, Complex, Error};

fn main() -> Result<(), Error> {
    let value = theta3(Complex::new(0.5_f64, 0.0), Complex::new(0.3, 0.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 1.3174008270968038, im: 0.0 }
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### theta4

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:**

```text
pub fn theta4<T: Float>(z: Complex<T>, q: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex<T>` | rad | Angle | Both parts finite |
| `q` | `Complex<T>` | none | Nome exp(i π tau) | Both parts finite; abs(q) <= 0.6 |

**Result:** `Complex<T>`, no unit: the theta value. Where needed, the fourth root of q is the principal root `exp(ln(q)/4)`.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `InvalidInput` includes `abs(q) >= 1`. Supply a nome with size at most 0.6.
- `Unsupported`: `0.6 < abs(q) < 1`. Choose a nome with size at most `THETA_Q_MAX`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: the series exceeds 200 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{theta4, Complex, Error};

fn main() -> Result<(), Error> {
    let value = theta4(Complex::new(0.5_f64, 0.0), Complex::new(0.3, 0.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.6691160041441827, im: 0.0 }
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### dedekind_eta

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:**

```text
pub fn dedekind_eta<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit. A complex number.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps, or the series or product exceeds 64 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{dedekind_eta, Complex, Error};

fn main() -> Result<(), Error> {
    let value = dedekind_eta(Complex::new(0.0_f64, 1.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.7682254223260566, im: 0.0 }
```

**Method:** It reduces `tau`, multiplies the eta product, and restores the factor `exp(i π r/12)` with the principal square root.

### eisenstein_e4

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:**

```text
pub fn eisenstein_e4<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit. A complex number. This is the normalized series of weight 4.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps, or the series or product exceeds 64 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{eisenstein_e4, Complex, Error};

fn main() -> Result<(), Error> {
    let value = eisenstein_e4(Complex::new(0.0_f64, 1.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 1.4557628922687091, im: 0.0 }
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### eisenstein_e6

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:**

```text
pub fn eisenstein_e6<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit. A complex number. This is the normalized series of weight 6.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps, or the series or product exceeds 64 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{eisenstein_e6, Complex, Error};

fn main() -> Result<(), Error> {
    let value = eisenstein_e6(Complex::new(0.0_f64, 1.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: -3.358796536299397e-16, im: 0.0 }
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### modular_discriminant

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:**

```text
pub fn modular_discriminant<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit. A complex number. Δ = η²⁴ can round to zero when too small for the type.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps, or the series or product exceeds 64 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{modular_discriminant, Complex, Error};

fn main() -> Result<(), Error> {
    let value = modular_discriminant(Complex::new(0.0_f64, 1.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.0017853698506421476, im: 0.0 }
```

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### klein_j

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:**

```text
pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit. A complex number. It is 1728 at `tau` = i. This is E4³/Δ, rather than j/1728.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps, or the series or product exceeds 64 terms. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{klein_j, Complex, Error};

fn main() -> Result<(), Error> {
    let value = klein_j(Complex::new(0.0_f64, 1.0))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 1728.0000000000036, im: 0.0 }
```

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### reduce_tau

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:**

```text
pub fn reduce_tau<T: Float>(tau: Complex<T>) -> Result<Reduced<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex<T>` | none | Period ratio | Both parts finite; Im(tau) > 0 |

**Result:** `Reduced<T>`, no unit: the reduced point and its matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `tau` | `Complex<T>` | none | New point; abs(Re(tau)) <= 1/2 and abs(tau) >= 1, within rounding tolerance. |
| `a`, `b`, `c`, `d` | `i64` each | none | Matrix entries; a*d - b*c = 1. |
| `eta_root` | `u8` | none | Index r in 0..=23 of exp(i π r/12). |

The new point is `(a*tau + b)/(c*tau + d)`.
The matrix has `c > 0`, or `c = 0` and `d = 1`.
The eta relation is `eta(new_tau) = exp(i π r/12) * sqrt(c*tau+d) * eta(tau)`.
The square root is the principal root.

**Errors:**

- `InvalidInput`: an input breaks a limit in the table. Supply finite inputs within those limits.
- `Unsupported`: a matrix entry reaches `2^24` for `f32` or `2^53` for `f64`. Use `f64` or a smaller shift of `tau`.
- `NoValue`: a result is not finite. Use `f64` or inputs farther from overflow or a pole.
- `NoConvergence`: reduction exceeds 1000 steps. Try less extreme inputs.

**Example:**

```rust
use ricemath_elliptic_modular::{reduce_tau, Complex, Error};

fn main() -> Result<(), Error> {
    let value = reduce_tau(Complex::new(0.0_f64, 0.5))?;
    println!("{value:?}");
    Ok(())
}
```

```output
Reduced { tau: Complex { re: -0.0, im: 2.0 }, a: 0, b: -1, c: 1, d: 0, eta_root: 21 }
```

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### Reduced::automorphy_factor

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Call:**

```text
pub fn automorphy_factor(&self, tau: Complex<T>) -> Complex<T>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `self` | `&Reduced<T>` | none | Reduction matrix | From reduce_tau at the original tau |
| `tau` | `Complex<T>` | none | Original period ratio | Finite parts; Im(tau) > 0 |

**Result:** `Complex<T>`, no unit: `c * tau + d`.

**Errors:**

No `Error` is returned. This method does not check inputs or overflow. Check `is_finite()` if you build a matrix yourself.

**Example:**

```rust
use ricemath_elliptic_modular::{reduce_tau, Complex, Error};

fn main() -> Result<(), Error> {
    let tau = Complex::new(0.0_f64, 0.5);
    let reduced = reduce_tau(tau)?;
    let value = reduced.automorphy_factor(tau);
    println!("{value:?}");
    Ok(())
}
```

```output
Complex { re: 0.0, im: 0.5 }
```

**Method:** It computes `c * tau + d` with one rounding in the real part.

## Errors

The root `Error` enum is non-exhaustive: a later release can add variants.
It implements `Display` and `core::error::Error`.
When you match its variants, add a fallback arm.
All inputs must be finite, and this includes the two components of a complex input.

- `InvalidInput { name, reason }`: NaN, infinity or an invalid domain. K and E reject `m > 1`. The nome and Jacobi functions reject `m` outside [0, 1]. The inverse nome rejects `q` outside [0, 1]. Theta rejects abs(q) >= 1. The reduction and the modular functions reject Im(tau) <= 0.
- `Unsupported { name, reason }`: theta with `0.6 < abs(q) < 1`, or a reduction matrix entry that reaches `2^MANTISSA_DIGITS`. Eta, E4, E6, Δ and j pass on the errors of the reduction.
- `NoValue { reason }`: a pole or a result that is not finite. Examples: K(1), a zero denominator in the complex Jacobi functions, and overflow in the theta or modular functions.
- `NoConvergence { reason }`: an AGM, Landen, reduction, theta or modular iteration does not meet its stop rule within its limit. The rustdoc of each function gives that limit.

## Number types

`Float` is a sealed trait. Only `f32` and `f64` implement it.
Choose the precision with an input suffix, for example `0.5_f32` or `0.5_f64`.
For complex arguments, use `Complex<f32>` or `Complex<f64>`.
A real parameter has the same underlying type.

The default `std` feature is on.
When you disable it, the crate builds as `no_std`.
The crate allocates no memory and forbids unsafe code.

`VERSION` gives the package version.
All transcendental operations use `libm`, so results have the same bits on every platform.

The Languages links give the other interfaces and build steps.
Python uses ctypes over C, with both precisions and platform wheels.
C is stateless, builds without `std` and gives the same bits as Rust.
C uses unsafe code only at its boundary.
WebAssembly has a JavaScript wrapper for Node and browsers in both precisions.
Go is a separate port with the standard library only and both precisions.
Perl is a separate port with core runtime modules only and no compiler.
MATLAB and Octave use the C library through one MEX gateway.
The Excel Office.js add-in uses WebAssembly.
The [Excel XLL add-in](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel-xll.md) uses C on 64-bit Windows desktop.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) has 1,649 f64 rows (118 error cases) and 1,571 f32 rows (148 error cases).
These counts are the sums over all its entries.
The report gives each component of a tuple separately.
Values were compared with mpmath at 60 decimal digits (400 for qfrom).
A second mpmath calculation checks the reference values.
SciPy supplies float64 comparisons for K, E and real Jacobi functions where available.
Rust tests also check identities, inverse pairs and transformations.
The largest measured scaled error is 18,140 for f64 cn and 44.10 for f32 cn.
The report calls this number `worst`: error divided by `eps * scale`.
`eps` is the gap from 1 to the next number of the type.
`scale` accounts for the value and, where needed, sensitivity to inputs.
This is not a relative-error guarantee.
Each reference row has its own acceptance factor and scale.
Near m = 1 and odd multiples of K, real cn and dn have larger measured errors.
The [specifications](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/spec/) give the scales and bounds.
Run `nice -n 10 tools/gate.sh` to check the reference comparisons, properties, report and default and `no_std` host builds.
The [platforms](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/platforms.md) document records the target coverage.

## Sources

The methods use the AGM, descending Landen transformation, Jacobi addition and imaginary transformations,
theta-null formulas, theta series and their periods, modular reduction, the eta product and Eisenstein q-series.
The Rust code was written from mathematical definitions. No upstream code was ported.
The source texts of the named formulas were not read.
mpmath and SciPy supply reference values. NumPy supplies a floating-point mirror for error bounds.
See [provenance and citation read states](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/PROVENANCE.md) for versions, licences and details.

## Release notes

### Unreleased

- Plain-language pages for each function, with inputs, results and failure cases.

### 0.1.1 (2026-12-08)

- A Rust README with an install step, an example and a function list.

### 0.1.0 (2026-12-07)

- Complete elliptic integrals, nome and inverse, real and complex Jacobi functions.
- Theta functions for complex arguments with abs(q) <= 0.6.
- Modular reduction, eta, E4, E6, discriminant and Klein j.
- All 23 functions at the crate root and in their modules.
- `Float`, `Complex`, `Error`, `THETA_Q_MAX`, both precisions and `no_std` support.
- No allocation. Transcendental math through `libm`.
- A report of measured errors against high-precision reference values.

See the full [changelog](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
