# ricemath-elliptic-modular

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

The library is written in Rust. It uses the arithmetic-geometric mean (AGM, a way to find a number by averaging two numbers again and again), the descending Landen transformation (a chain of steps that makes the problem smaller each time) and q-series (sums of powers of a small number `q`).

- `no_std`: turn off the default `std` feature.
- The crate does not allocate memory.
- The crate has no unsafe code.
- The functions work with `f32` and `f64`, for real and complex arguments.
- All transcendental math uses `libm` through the `Float` trait.

The native [Ada port](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) uses Ada 2022 generic packages and Alire.

## Install

Run this command in your project:

```sh
cargo add ricemath-elliptic-modular
```

Or put this line in the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-elliptic-modular = "0.1"
```

The crate needs Rust 1.85 or newer (edition 2024). It is tested on Linux, macOS and Windows, on x86_64 and arm64, and on big-endian and RISC-V Linux targets. The [platforms page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/platforms.md) lists the details.

To use the crate without the standard library (`no_std`), add `default-features = false` to the dependency.

Import the functions from the crate root, for example `use ricemath_elliptic_modular::{Complex, Error, ellipe, ellipk};`.

The Languages line at the top of this page links the pages for the other languages. Install the Perl module with `cpanm Math::RiceMath::EllipticModular`. See the [Perl page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) for details. The Go module is on proxy.golang.org: install it with `go get ricemath.com/elliptic-modular@v0.1.2`. The C library, the MATLAB and Octave package and the Excel add-ins are in the repository and in no package registry. Build them from a checkout, as the page of each language says.

See [Worked examples](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/examples.md) for practical examples across function groups.

## Quick start

This program gets a result. It calculates K and E at the parameter `m = 1/2`. Then it checks the Legendre relation.

```rust
use ricemath_elliptic_modular::{ellipe, ellipk};

fn main() -> Result<(), ricemath_elliptic_modular::Error> {
    let m = 0.5_f64;
    let k = ellipk(m)?;
    let e = ellipe(m)?;
    let complementary_k = ellipk(1.0 - m)?;
    let complementary_e = ellipe(1.0 - m)?;
    let legendre = e * complementary_k + complementary_e * k
        - k * complementary_k;
    println!("K = {k:.6}, E = {e:.6}");
    println!("Legendre relation = {legendre:.6}");
    Ok(())
}
```

It prints:

```text
K = 1.854075, E = 1.350644
Legendre relation = 1.570796
```

This program shows an error. The parameter `m = 1.5` is more than 1, so `ellipk` returns an error.

```rust
use ricemath_elliptic_modular::{Error, ellipk};

fn main() {
    match ellipk(1.5_f64) {
        Ok(k) => println!("K = {k}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(other) => println!("other error: {other}"),
    }
}
```

It prints:

```text
bad input m: outside the domain of the function
```

## Functions

The crate root re-exports every function below. Each function returns `Result<value, Error>`.
The parameter is `m = k²`, where `k` is the modulus (a number that sets the shape of the ellipse).
All quantities have no unit, except angles. Amplitudes and the angle `z` of the theta functions are in radians (rad).
The theta nome is `q = exp(i π tau)`. The modular q-series use `exp(2 π i tau)`.
`T` in a signature means `f32` or `f64`. Each function works with both types, and the section of a function covers both.
Each name in the index links to its section.

Guides by task:

- [Compute complete elliptic integrals K and E from parameter m](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/complete-elliptic-integrals-from-parameter.md).
- [Convert between elliptic nome q and parameter m](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/elliptic-nome-and-parameter.md).
- [Compute real Jacobi sn, cn, dn and amplitude](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/real-jacobi-elliptic-functions.md).
- [Compute complex Jacobi sn, cn and dn](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/complex-jacobi-elliptic-functions.md).
- [Compute Jacobi theta functions from a complex nome](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/jacobi-theta-functions-from-nome.md).
- [Reduce tau to the modular fundamental domain](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/reduce-tau-to-fundamental-domain.md).
- [Compute Dedekind eta, Eisenstein series, discriminant and Klein j](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/modular-functions-from-tau.md).

The [guide index](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/index.md) has a map: "Which function do I need?".

| Function | What it gives |
|---|---|
| [`ellipk`](#ellipk) | Gives the quarter length of the swing path for a pendulum, in a scaled form. |
| [`ellipe`](#ellipe) | Gives the arc length of an ellipse, in a scaled form. |
| [`nome`](#nome) | Turns the parameter `m` into the nome `q`. |
| [`parameter_from_nome`](#parameter_from_nome) | Turns the nome `q` back into the parameter `m`. |
| [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) | Gives the three Jacobi values for one input, in one call. |
| [`jacobi_sn`](#jacobi_sn) | Tells you the sine-like Jacobi value. |
| [`jacobi_cn`](#jacobi_cn) | Tells you the cosine-like Jacobi value. |
| [`jacobi_dn`](#jacobi_dn) | Tells you the third Jacobi value, dn. |
| [`jacobi_am`](#jacobi_am) | Tells you the angle of the swing, in radians, that matches the input `u`. |
| [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) | Gives the three Jacobi values for a complex input, in one call. |
| [`jacobi_sn_complex`](#jacobi_sn_complex) | Tells you the sine-like Jacobi value for a complex input. |
| [`jacobi_cn_complex`](#jacobi_cn_complex) | Tells you the cosine-like Jacobi value for a complex input. |
| [`jacobi_dn_complex`](#jacobi_dn_complex) | Tells you the third Jacobi value for a complex input. |
| [`theta1`](#theta1) | Tells you the value of the theta function number 1 at the point `z`. |
| [`theta2`](#theta2) | Tells you the value of the theta function number 2 at the point `z`. |
| [`theta3`](#theta3) | Tells you the value of the theta function number 3 at the point `z`. |
| [`theta4`](#theta4) | Tells you the value of the theta function number 4 at the point `z`. |
| [`reduce_tau`](#reduce_tau) | Moves `tau` to the point of the same family that is easiest to use. |
| [`dedekind_eta`](#dedekind_eta) | Tells you the Dedekind eta value at `tau`. |
| [`eisenstein_e4`](#eisenstein_e4) | Tells you the Eisenstein series E4 at `tau`. |
| [`eisenstein_e6`](#eisenstein_e6) | Tells you the Eisenstein series E6 at `tau`. |
| [`modular_discriminant`](#modular_discriminant) | Tells you the modular discriminant at `tau`. |
| [`klein_j`](#klein_j) | Tells you the Klein j-invariant at `tau`. |

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:**

```rust
pub fn ellipk<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number. It must be a finite number and not more than 1.

**Result:** Type: `T`. Unit: none. A real number greater than 0. It is pi/2 when `m` is 0.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

**Example:**

```rust
use ricemath_elliptic_modular::ellipk;
let k = ellipk(0.5_f64)?;
println!("{k:.6}");
```

It prints:

```text
1.854075
```

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:**

```rust
pub fn ellipe<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number. It must be a finite number and not more than 1.

**Result:** Type: `T`. Unit: none. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `m` is not finite or is more than 1. It can fail when the iteration does not settle.

**Example:**

```rust
use ricemath_elliptic_modular::ellipe;
let e = ellipe(0.5_f64)?;
println!("{e:.6}");
```

It prints:

```text
1.350644
```

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:**

```rust
pub fn nome<T: Float>(m: T) -> Result<T, Error>
```

**Inputs:**

- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: none. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.

Details: `m` is not a number from 0 to 1.

**Example:**

```rust
use ricemath_elliptic_modular::nome;
let q = nome(0.5_f64)?;
println!("{q:.6}");
```

It prints:

```text
0.043214
```

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `parameter_from_nome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:**

```rust
pub fn parameter_from_nome<T: Float>(q: T) -> Result<T, Error>
```

**Inputs:**

- `q`: Type: `T`. Unit: none. Meaning: the nome. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: none. A real number `m` from 0 to 1.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Example:**

```rust
use ricemath_elliptic_modular::parameter_from_nome;
let m = parameter_from_nome(0.1_f64)?;
println!("{m:.6}");
```

It prints:

```text
0.802403
```

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `jacobi_sn_cn_dn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:**

```rust
pub fn jacobi_sn_cn_dn<T: Float>(u: T, m: T) -> Result<(T, T, T), Error>
```

**Inputs:**

- `u`: Type: `T`. Unit: none. Meaning: the argument. Limits: any finite real number.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `(T, T, T)`. Unit: none. Three real numbers: sn, cn and dn. The tuple holds (sn, cn, dn).

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Example:**

```rust
use ricemath_elliptic_modular::jacobi_sn_cn_dn;
let (sn, cn, dn) = jacobi_sn_cn_dn(0.5_f64, 0.5)?;
println!("{sn:.6} {cn:.6} {dn:.6}");
```

It prints:

```text
0.470750 0.882266 0.942972
```

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `jacobi_sn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:**

```rust
pub fn jacobi_sn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

- `u`: Type: `T`. Unit: none. Meaning: the argument. Limits: any finite real number.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: none. A real number from -1 to 1.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `u` is not finite. `m` is not a number from 0 to 1.

**Example:**

```rust
use ricemath_elliptic_modular::jacobi_sn;
let sn = jacobi_sn(0.5_f64, 0.5)?;
println!("{sn:.6}");
```

It prints:

```text
0.470750
```

**Method:** It uses the descending Landen transformation.

### `jacobi_cn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:**

```rust
pub fn jacobi_cn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

- `u`: Type: `T`. Unit: none. Meaning: the argument. Limits: any finite real number.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: none. A real number from -1 to 1.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `u` is not finite. `m` is not a number from 0 to 1.

**Example:**

```rust
use ricemath_elliptic_modular::jacobi_cn;
let cn = jacobi_cn(0.5_f64, 0.5)?;
println!("{cn:.6}");
```

It prints:

```text
0.882266
```

**Method:** It uses the descending Landen transformation.

### `jacobi_dn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:**

```rust
pub fn jacobi_dn<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

- `u`: Type: `T`. Unit: none. Meaning: the argument. Limits: any finite real number.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: none. A real number. It is never less than the square root of 1 - `m`.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `u` is not finite. `m` is not a number from 0 to 1.

**Example:**

```rust
use ricemath_elliptic_modular::jacobi_dn;
let dn = jacobi_dn(0.5_f64, 0.5)?;
println!("{dn:.6}");
```

It prints:

```text
0.942972
```

**Method:** It uses the descending Landen transformation.

### `jacobi_am`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:**

```rust
pub fn jacobi_am<T: Float>(u: T, m: T) -> Result<T, Error>
```

**Inputs:**

- `u`: Type: `T`. Unit: none. Meaning: the argument. Limits: any finite real number.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `T`. Unit: radians (rad). A real number, in radians.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `u` is not finite. `m` is not a number from 0 to 1.

**Example:**

```rust
use ricemath_elliptic_modular::jacobi_am;
let am = jacobi_am(0.5_f64, 0.5)?;
println!("{am:.6}");
```

It prints:

```text
0.490141
```

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `jacobi_sn_cn_dn_complex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:**

```rust
pub fn jacobi_sn_cn_dn_complex<T: Float>(
    z: Complex<T>,
    m: T,
) -> Result<(Complex<T>, Complex<T>, Complex<T>), Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: both parts must be finite.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

`Complex<T>` is a struct with two public fields: `re` (the real part, type `T`) and `im` (the imaginary part, type `T`). Make a value with `Complex::new(re, im)`.

**Result:** Type: `(Complex<T>, Complex<T>, Complex<T>)`. Unit: none. Three complex numbers: sn, cn and dn.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, jacobi_sn_cn_dn_complex};
let z = Complex::new(0.5_f64, 0.25);
let (sn, cn, dn) = jacobi_sn_cn_dn_complex(z, 0.5)?;
println!("{:.6} {:.6}", sn.re, sn.im);
println!("{:.6} {:.6}", cn.re, cn.im);
println!("{:.6} {:.6}", dn.re, dn.im);
```

It prints:

```text
0.489964 0.209796
0.903817 -0.113731
0.951259 -0.054030
```

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `jacobi_sn_complex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:**

```rust
pub fn jacobi_sn_complex<T: Float>(
    z: Complex<T>,
    m: T,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: both parts must be finite.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, jacobi_sn_complex};
let z = Complex::new(0.5_f64, 0.25);
let sn = jacobi_sn_complex(z, 0.5)?;
println!("{:.6} {:.6}", sn.re, sn.im);
```

It prints:

```text
0.489964 0.209796
```

**Method:** It takes sn from the joined complex values.

### `jacobi_cn_complex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:**

```rust
pub fn jacobi_cn_complex<T: Float>(
    z: Complex<T>,
    m: T,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: both parts must be finite.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, jacobi_cn_complex};
let z = Complex::new(0.5_f64, 0.25);
let cn = jacobi_cn_complex(z, 0.5)?;
println!("{:.6} {:.6}", cn.re, cn.im);
```

It prints:

```text
0.903817 -0.113731
```

**Method:** It takes cn from the joined complex values.

### `jacobi_dn_complex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:**

```rust
pub fn jacobi_dn_complex<T: Float>(
    z: Complex<T>,
    m: T,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: both parts must be finite.
- `m`: Type: `T`. Unit: none. Meaning: the parameter. Limits: a real number from 0 to 1, including both.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, jacobi_dn_complex};
let z = Complex::new(0.5_f64, 0.25);
let dn = jacobi_dn_complex(z, 0.5)?;
println!("{:.6} {:.6}", dn.re, dn.im);
```

It prints:

```text
0.951259 -0.054030
```

**Method:** It takes dn from the joined complex values.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:**

```rust
pub fn theta1<T: Float>(
    z: Complex<T>,
    q: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: rad. Meaning: a complex angle. Limits: both parts must be finite.
- `q`: Type: `Complex<T>`. Unit: none. Meaning: the nome. Limits: a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

The constant `THETA_Q_MAX` is `0.6`. It is the largest size of `q` that the theta functions accept.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, theta1};
let z = Complex::new(0.3_f64, 0.0);
let q = Complex::new(0.2_f64, 0.0);
let t = theta1(z, q)?;
println!("{:.6} {:.6}", t.re, t.im);
```

It prints:

```text
0.353431 0.000000
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:**

```rust
pub fn theta2<T: Float>(
    z: Complex<T>,
    q: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: rad. Meaning: a complex angle. Limits: both parts must be finite.
- `q`: Type: `Complex<T>`. Unit: none. Meaning: the nome. Limits: a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, theta2};
let z = Complex::new(0.3_f64, 0.0);
let q = Complex::new(0.2_f64, 0.0);
let t = theta2(z, q)?;
println!("{:.6} {:.6}", t.re, t.im);
```

It prints:

```text
1.311006 0.000000
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:**

```rust
pub fn theta3<T: Float>(
    z: Complex<T>,
    q: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: rad. Meaning: a complex angle. Limits: both parts must be finite.
- `q`: Type: `Complex<T>`. Unit: none. Meaning: the nome. Limits: a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, theta3};
let z = Complex::new(0.3_f64, 0.0);
let q = Complex::new(0.2_f64, 0.0);
let t = theta3(z, q)?;
println!("{:.6} {:.6}", t.re, t.im);
```

It prints:

```text
1.331294 0.000000
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:**

```rust
pub fn theta4<T: Float>(
    z: Complex<T>,
    q: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `z`: Type: `Complex<T>`. Unit: rad. Meaning: a complex angle. Limits: both parts must be finite.
- `q`: Type: `Complex<T>`. Unit: none. Meaning: the nome. Limits: a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.

Details: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, theta4};
let z = Complex::new(0.3_f64, 0.0);
let q = Complex::new(0.2_f64, 0.0);
let t = theta4(z, q)?;
println!("{:.6} {:.6}", t.re, t.im);
```

It prints:

```text
0.671026 0.000000
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `reduce_tau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:**

```rust
pub fn reduce_tau<T: Float>(
    tau: Complex<T>,
) -> Result<Reduced<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Reduced<T>`. Unit: none. A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

| Field | Type | Meaning |
|---|---|---|
| `tau` | `Complex<T>` | The reduced point, in the fundamental domain. |
| `a`, `b`, `c`, `d` | `i64` | The entries of the matrix. They give `tau' = (a tau + b) / (c tau + d)` with `a d - b c = 1`. |
| `eta_root` | `u8` | The index `r`, from 0 to 23, of the 24th root of unity `exp(i pi r / 12)` of the eta transformation. |

`Reduced<T>` has the method `automorphy_factor`. It gives the factor `c tau + d` at the input point.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, reduce_tau};
let tau = Complex::new(0.3_f64, 0.2);
let r = reduce_tau(tau)?;
println!("{:.6} {:.6}", r.tau.re, r.tau.im);
println!("{} {} {} {} {}", r.a, r.b, r.c, r.d, r.eta_root);
```

It prints:

```text
-0.307692 1.538462
2 -1 1 0 23
```

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `dedekind_eta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:**

```rust
pub fn dedekind_eta<T: Float>(
    tau: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, dedekind_eta};
let tau = Complex::new(0.1_f64, 1.2);
let eta = dedekind_eta(tau)?;
println!("{:.6} {:.6}", eta.re, eta.im);
```

It prints:

```text
0.729844 0.018883
```

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `eisenstein_e4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:**

```rust
pub fn eisenstein_e4<T: Float>(
    tau: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, eisenstein_e4};
let tau = Complex::new(0.1_f64, 1.2);
let e4 = eisenstein_e4(tau)?;
println!("{:.6} {:.6}", e4.re, e4.im);
```

It prints:

```text
1.103385 0.075558
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `eisenstein_e6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:**

```rust
pub fn eisenstein_e6<T: Float>(
    tau: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, eisenstein_e6};
let tau = Complex::new(0.1_f64, 1.2);
let e6 = eisenstein_e6(tau)?;
println!("{:.6} {:.6}", e6.re, e6.im);
```

It prints:

```text
0.781841 -0.161937
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `modular_discriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:**

```rust
pub fn modular_discriminant<T: Float>(
    tau: Complex<T>,
) -> Result<Complex<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Complex<T>`. Unit: none. A complex number.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, modular_discriminant};
let tau = Complex::new(0.1_f64, 1.2);
let delta = modular_discriminant(tau)?;
println!("{:.6} {:.6}", delta.re, delta.im);
```

It prints:

```text
0.000428 0.000306
```

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `klein_j`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:**

```rust
pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
```

**Inputs:**

- `tau`: Type: `Complex<T>`. Unit: none. Meaning: a complex number. Limits: a finite number. Its imaginary part must be greater than 0.

**Result:** Type: `Complex<T>`. Unit: none. A complex number. It is 1728 at `tau` = i.

**Errors:**

- `Error::InvalidInput`: an input is NaN, infinite or outside the limits in the table. Give inputs that meet the limits in the Inputs table.
- `Error::Unsupported`: the input is valid, but this release does not support it. Give a point that this release supports.
- `Error::NoValue`: the true value is a pole, or the result is not a finite number of the type. Move the input away from the pole, or use a smaller input.
- `Error::NoConvergence`: an iteration does not meet its stop rule within its limit. Move the input away from the edge of its domain.

Details: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Example:**

```rust
use ricemath_elliptic_modular::{Complex, klein_j};
let j = klein_j(Complex::new(0.0_f64, 1.0))?;
println!("{:.3} {:.3}", j.re, j.im);
```

It prints:

```text
1728.000 0.000
```

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

## Errors

Every function returns `Result<value, Error>`.
`Error` is a non-exhaustive enum. When you match its variants, add a fallback arm.
It implements `Display` and `core::error::Error`.
All inputs must be finite. This includes the two parts of a complex input.

- `InvalidInput { name, reason }`: an input is NaN, infinite or outside its domain. K and E reject `m > 1`. The nome and the Jacobi functions reject `m` outside [0, 1]. The inverse nome rejects `q` outside [0, 1]. Theta rejects abs(q) >= 1. The reduction and the modular functions reject Im(tau) <= 0.
- `Unsupported { name, reason }`: theta with `0.6 < abs(q) < 1`, or a reduction matrix entry that reaches `2^MANTISSA_DIGITS`. Eta, E4, E6, the discriminant and j pass on the errors of the reduction.
- `NoValue { reason }`: a pole or a result that is not finite. Examples: K(1), a zero denominator in the complex Jacobi functions, and overflow in the theta or modular functions.
- `NoConvergence { reason }`: an iteration does not meet its stop rule within its limit. The rustdoc of each function gives that limit.

## Number types

Choose the precision with the type of the input, for example `0.5_f32` or `0.5_f64`.
For complex arguments, use `Complex<f32>` or `Complex<f64>`.
A real parameter has the same type as the complex part.
The `Float` trait supports only `f32` and `f64`.
`VERSION` gives the package version.
The default `std` feature is on. When you turn it off, the crate builds as `no_std`.
The crate allocates no memory and forbids unsafe code.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time.
Where `docs/number-forms.tsv` says `native` for `f32`, the function already takes `f32`, as in `ellipk(0.5_f32)`, which gives `Ok(1.8540746)`.
The form `name_u` takes measured numbers, a value with its standard deviation.
The form `name_ratio` takes integers and exact ratios: a whole number of 32 or 64 bits, or a pair `(numerator, denominator)` of 64-bit integers.
For example, `ellipk_ratio((1_i64, 2_i64))` gives `Ok(1.8540746773013717)`, the same as `ellipk(0.5_f64)`.
The ratio input is exact. The result is rounded one time to `f64`, so it is exact only when the true value is itself an `f64` number.
A 64-bit integer that `f64` cannot hold, such as 9007199254740993, is an error: `ellipk_ratio(9_007_199_254_740_993_i64)` gives `Err(InvalidInput { .. })`, not a rounded number.
The file `docs/number-forms.tsv` lists which forms each function has.

## Numbers with an uncertainty

You do not need this section to use the library. The calls above stay as they are.
If an input is a measured number, you can pass a value and a standard deviation, and get both back.
The `Measured` type is shared by the ricemath libraries (crate `ricemath-core`), so a measured value of another ricemath library needs no conversion.

| Plain call | Uncertain call |
|---|---|
| `let k = ellipk(0.5_f64)?;` | `let r = ellipk_u(Measured::new(0.5_f64, 0.01)?)?;` |

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) has an example in each language.

## Accuracy

We compared each function with values that we calculated at high precision (60 digits, and 400 digits for the nome). We also checked identities and transformations in Rust tests.
The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) lists the result for each function that has reference rows, in `f64` and in `f32`. A test checks that each documented function is in the report or has a stated reason why it is not.
The value `worst` in the report is the measured error divided by `eps * scale`. It is not a guarantee of relative error.
For most functions, `worst` is below 30.
The largest values are `jacobi_cn` (18140 for `f64`, 44.1 for `f32`) and `jacobi_dn` (16200 for `f64`, 31.2 for `f32`).
They are large near `m = 1` and near odd multiples of K, where real cn and dn are small and the relative error grows.
The [platforms page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/platforms.md) records the target coverage.

## Sources

We wrote the code new from the mathematical definitions: the AGM form of the complete elliptic integrals, the descending Landen transformation, the addition formulas of the Jacobi functions, the theta series, the q-series of the Eisenstein series, the eta product and the transformations of the modular group. We did not port code from another library.
The reference values come from mpmath (BSD-3-Clause) and scipy.special (BSD-3-Clause), used as reference programs only. We did not read their source code.
The NIST Digital Library of Mathematical Functions names the definitions. We did not read it for this release.
The [provenance page](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/PROVENANCE.d/_frame.md) gives the details, with the table of sources and what was read.

## Additional measured forms

These Rust forms take independent `Measured` inputs and return marginal `Uncertain`
outputs. Values retain the plain result bits. See
[the method notes](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/methods/uncertain_rest.md) for precision and correlation limits.

| Function | Measured inputs | Output order and units |
| --- | --- | --- |
| `curve::euler_factor_u` | `s` | Euler factor, dimensionless |
| `curve::l_series_u` | `s` | Partial sum and nominal truncation bound, dimensionless |
| `jacobi_complex::jacobi_sn_cn_dn_complex_u` | `z.re`, `z.im`, `m` | sn.re, sn.im, cn.re, cn.im, dn.re, dn.im; dimensionless |
| `jacobi_complex::jacobi_sn_complex_u` | `z.re`, `z.im`, `m` | re, im; dimensionless |
| `jacobi_complex::jacobi_cn_complex_u` | `z.re`, `z.im`, `m` | re, im; dimensionless |
| `jacobi_complex::jacobi_dn_complex_u` | `z.re`, `z.im`, `m` | re, im; dimensionless |

## Release notes

### 0.1.2 (2026-12-14)

- New plain-language section for each function in this page: what it answers, its inputs and limits, its result and its errors.

### 0.1.1 (2026-12-08)

- A new README for users of the crate, with an install step, an example and a list of the functions.

### 0.1.0 (2026-12-07)

- Complete elliptic integrals: `ellipk` and `ellipe` for finite `m <= 1`.
- Nome and inverse: `nome` and `parameter_from_nome`.
- Real Jacobi functions: `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn` and `jacobi_am`.
- Complex Jacobi functions: `jacobi_sn_cn_dn_complex`, `jacobi_sn_complex`, `jacobi_cn_complex` and `jacobi_dn_complex`.
- Theta functions: `theta1`, `theta2`, `theta3` and `theta4` for complex arguments and `abs(q) <= 0.6`.
- Modular functions: `reduce_tau`, `dedekind_eta`, `eisenstein_e4`, `eisenstein_e6`, `modular_discriminant` and `klein_j`.
- All 23 functions are at the crate root and in their modules. The crate has the `Float` trait, `Complex`, `Error` and `THETA_Q_MAX`. It works with `f32` and `f64`, needs no allocation, uses `libm` and supports `no_std`.
- A validation report lists the measured errors of each function.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The [bibliography](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/bibliography/README.md) names the source of each function.
