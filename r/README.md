# ricemath-elliptic-modular for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

## What it does

This R package calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
You give a function a number. It gives back the value, or a clear error when the input is not valid.

## Install

The package is in no package registry. You build it from the source.
You need R 4 or later, a C compiler, Git and Rust (with `cargo`). This page is tested on Linux only.

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular
cargo build --release -p ricemath-elliptic-modular-capi
RICEMATH_ELLIPTIC_ROOT="$PWD" R CMD INSTALL r
```

`RICEMATH_ELLIPTIC_ROOT` is the folder that you cloned.

## Example

This finds the time of one swing of a pendulum that is 1 m long and starts at 90 degrees.

```r
library(ricemathelliptic)

angle <- pi / 2
m <- sin(angle / 2)^2
period <- 4 * sqrt(1 / 9.81) * ellipk(m)
cat(sprintf("%.6f s\n", period))

v <- jacobi_sn_cn_dn(0.5, m)
cat(sprintf("sn=%.6f cn=%.6f dn=%.6f\n", v$sn, v$cn, v$dn))
```

The output is:

```text
2.367842 s
sn=0.470750 cn=0.882266 dn=0.942972
```

## How to read an error

A function that cannot give a value stops with an R error. Your R session stays open. Catch the error with `tryCatch`:

```r
tryCatch(
  ellipk(2),
  elliptic_error = function(e) cat(conditionMessage(e), "\n")
)
```

The error object `e` has these parts:

- `e$kind`: `invalid_input` (the input is not allowed), `unsupported` (the input is valid, but this library does not compute it), `no_value` (there is no finite answer) or `no_convergence` (the calculation did not settle).
- `e$field`: the name of the input that is at fault. It is empty for `no_value` and `no_convergence`.
- `e$reason`: a short text that says why.
- `e$code`: the number that the C library gives.

The class of the error is also `elliptic_` plus the kind, for example `elliptic_no_value`.
If you give a text, or more than one number, R gives a plain error.

## Inputs and results

- Each input is one number. To use a list of numbers, call the function with `sapply` or `vapply`.
- A complex input is an R complex number, for example `0.3+0.2i`.
- Angles are in radians. The other inputs and results have no unit.
- The parameter `m` is the square of the modulus `k`.
- A function that gives more than one value returns a list, for example `list(sn, cn, dn)`.
- `reduce_tau` returns the list `tau`, `a`, `b`, `c`, `d`, `eta_root`. Give that list to `automorphy_factor`.
- Each function has a second form that ends in `_f32`. It calculates in single precision, so it is less accurate.
- `theta_q_max()` gives the largest size of `q` for the theta functions. `reduce_max_steps()` gives the step limit of `reduce_tau`. `library_version()` gives the version of the C library.

## Complete elliptic integrals

### ellipk

`ellipk(m)`, and `ellipk_f32` in single precision.

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

### ellipe

`ellipe(m)`, and `ellipe_f32` in single precision.

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

## Nome

### nome

`nome(m)`, and `nome_f32` in single precision.

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

### parameter_from_nome

`parameter_from_nome(q)`, and `parameter_from_nome_f32` in single precision.

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

## Real Jacobi functions

### jacobi_sn_cn_dn

`jacobi_sn_cn_dn(u, m)`, and `jacobi_sn_cn_dn_f32` in single precision.

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

### jacobi_sn

`jacobi_sn(u, m)`, and `jacobi_sn_f32` in single precision.

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_cn

`jacobi_cn(u, m)`, and `jacobi_cn_f32` in single precision.

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_dn

`jacobi_dn(u, m)`, and `jacobi_dn_f32` in single precision.

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_am

`jacobi_am(u, m)`, and `jacobi_am_f32` in single precision.

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

## Complex Jacobi functions

### jacobi_sn_cn_dn_complex

`jacobi_sn_cn_dn_complex(z, m)`, and `jacobi_sn_cn_dn_complex_f32` in single precision.

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

### jacobi_sn_complex

`jacobi_sn_complex(z, m)`, and `jacobi_sn_complex_f32` in single precision.

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_cn_complex

`jacobi_cn_complex(z, m)`, and `jacobi_cn_complex_f32` in single precision.

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_dn_complex

`jacobi_dn_complex(z, m)`, and `jacobi_dn_complex_f32` in single precision.

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

## Theta functions

### theta1

`theta1(z, q)`, and `theta1_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta2

`theta2(z, q)`, and `theta2_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta3

`theta3(z, q)`, and `theta3_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta4

`theta4(z, q)`, and `theta4_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

## Modular functions

### dedekind_eta

`dedekind_eta(tau)`, and `dedekind_eta_f32` in single precision.

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e4

`eisenstein_e4(tau)`, and `eisenstein_e4_f32` in single precision.

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e6

`eisenstein_e6(tau)`, and `eisenstein_e6_f32` in single precision.

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### modular_discriminant

`modular_discriminant(tau)`, and `modular_discriminant_f32` in single precision.

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### klein_j

`klein_j(tau)`, and `klein_j_f32` in single precision.

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

## Modular group

### reduce_tau

`reduce_tau(tau)`, and `reduce_tau_f32` in single precision.

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

### automorphy_factor

`automorphy_factor(r, tau)`, and `automorphy_factor_f32` in single precision.

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Inputs:**
- `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.

**Result:** A complex number.

**It fails when:** It does not return an error.

## Additional functions

### carlson_rf

`carlson_rf(x, y, z)`, and `carlson_rf_f32` in single precision.

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rd

`carlson_rd(x, y, z)`, and `carlson_rd_f32` in single precision.

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rc

`carlson_rc(x, y)`, and `carlson_rc_f32` in single precision.

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rj

`carlson_rj(x, y, z, p)`, and `carlson_rj_f32` in single precision.

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rg

`carlson_rg(x, y, z)`, and `carlson_rg_f32` in single precision.

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipf

`ellipf(phi, m)`, and `ellipf_f32` in single precision.

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipe_incomplete

`ellipe_incomplete(phi, m)`, and `ellipe_incomplete_f32` in single precision.

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi

`ellippi(n, m)`, and `ellippi_f32` in single precision.

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi_incomplete

`ellippi_incomplete(n, phi, m)`, and `ellippi_incomplete_f32` in single precision.

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_sn_cn_dn_any_m

`jacobi_sn_cn_dn_any_m(u, m)`, and `jacobi_sn_cn_dn_any_m_f32` in single precision.

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_sn_any_m

`jacobi_sn_any_m(u, m)`, and `jacobi_sn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_cn_any_m

`jacobi_cn_any_m(u, m)`, and `jacobi_cn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_dn_any_m

`jacobi_dn_any_m(u, m)`, and `jacobi_dn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_arcsn

`jacobi_arcsn(x, m)`, and `jacobi_arcsn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arccn

`jacobi_arccn(x, m)`, and `jacobi_arccn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arcdn

`jacobi_arcdn(x, m)`, and `jacobi_arcdn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_epsilon

`jacobi_epsilon(u, m)`, and `jacobi_epsilon_f32` in single precision.

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_zeta

`jacobi_zeta(u, m)`, and `jacobi_zeta_f32` in single precision.

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### eisenstein_e2

`eisenstein_e2(tau)`, and `eisenstein_e2_f32` in single precision.

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g2

`weierstrass_g2(tau)`, and `weierstrass_g2_f32` in single precision.

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g3

`weierstrass_g3(tau)`, and `weierstrass_g3_f32` in single precision.

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p

`weierstrass_p(z, tau)`, and `weierstrass_p_f32` in single precision.

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p_prime

`weierstrass_p_prime(z, tau)`, and `weierstrass_p_prime_f32` in single precision.

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_zeta

`weierstrass_zeta(z, tau)`, and `weierstrass_zeta_f32` in single precision.

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_sigma

`weierstrass_sigma(z, tau)`, and `weierstrass_sigma_f32` in single precision.

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta1_prime

`theta1_prime(z, q)`, and `theta1_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta2_prime

`theta2_prime(z, q)`, and `theta2_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta3_prime

`theta3_prime(z, q)`, and `theta3_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta4_prime

`theta4_prime(z, q)`, and `theta4_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta_tau

`theta_tau(z, tau)`, and `theta_tau_f32` in single precision.

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

## Uncertain numbers

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

A plain call does not change. A caller who has a measured number can give an object of the S3 class `uncertain` (a nominal value and a standard deviation `std_dev`) in any argument, mixed with plain numbers. The package needs no extra package for this: it knows only the class name and the accessors `nominal()` and `std_dev()`.

```r
ellipk(0.5)                # plain call
ellipk(uncertain_m)        # uncertain call, same name; uncertain_m is an object of class uncertain
```

- The value has the same bits as the plain result. The `std_dev` has the unit of the input.
- The result is made with the operators of the class, so a correlation with other numbers stays. The same object in two arguments has correlation 1.
- If a nominal value is within 2 standard deviations of the end of its range, the call gives the full result and a warning of class `near_limit` that names the input (`w$input`).
- A function with more than one value (`jacobi_sn_cn_dn`) gives an uncertain value in each field. A field that is unavailable is `NA`, and `unavailable` gives the reason; printing the result shows it.
- A `std_dev` that is negative, infinite or `NaN` is an error of class `elliptic_bad_std_dev`.
- The functions that take a complex number, `reduce_tau` and the `_f32` forms take no uncertain number.

## Curves over prime fields

### curve_discriminant

`curve_discriminant(a, b)`

**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b. A curve is smooth when this number is not 0.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.

**Result:** A real number: the exact whole number as a double (exact up to 2^53).

**It fails when:** It does not fail for whole numbers within the limits.

### curve_j_invariant

`curve_j_invariant(a, b)`

**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a real number. Two curves over the complex numbers have the same shape when their j-invariants are equal.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.

**Result:** A real number, no unit.

**It fails when:** The curve is singular (the discriminant is 0).

### curve_j_invariant_fraction

`curve_j_invariant_fraction(a, b)`

**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two whole numbers.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.

**Result:** A list with `num` and `den`, each a real number that holds a whole number. `den` is above 0.

**It fails when:** The curve is singular (the discriminant is 0).

### curve_is_on_curve

`curve_is_on_curve(a, b, p, pt)`

**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `pt`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.

**Result:** `TRUE` when the point is on the curve, else `FALSE`.

**It fails when:** An input is outside its limits, for example `p` is not prime.

### curve_neg

`curve_neg(a, b, p, pt)`

**In plain words:** Gives the negative of a point of the curve over the field with p elements. It has the same x and the opposite y.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `pt`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.

**Result:** A point: a list with `infinity` (0 or 1), `x` and `y`.

**It fails when:** An input is outside its limits, for example `p` is not prime. The point is not on the curve.

### curve_add

`curve_add(a, b, p, p1, p2)`

**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `p1`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.
- `p2`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.

**Result:** A point: a list with `infinity` (0 or 1), `x` and `y`.

**It fails when:** An input is outside its limits, for example `p` is not prime. A point is not on the curve.

### curve_double

`curve_double(a, b, p, pt)`

**In plain words:** Gives twice a point of the curve over the field with p elements.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `pt`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.

**Result:** A point: a list with `infinity` (0 or 1), `x` and `y`.

**It fails when:** An input is outside its limits, for example `p` is not prime. The point is not on the curve.

### curve_scalar_mul

`curve_scalar_mul(a, b, p, pt, k)`

**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `pt`, a point: a list with `x` and `y` (whole numbers below `p`), or `list(infinity = TRUE)` for the point at infinity.
- `k`, the factor: a whole number from 0 to 2^53.

**Result:** A point: a list with `infinity` (0 or 1), `x` and `y`.

**It fails when:** An input is outside its limits, for example `p` is not prime. The point is not on the curve.

### curve_point_count

`curve_point_count(a, b, p)`

**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.

**Result:** A real number that holds the whole number of points.

**It fails when:** An input is outside its limits, for example `p` is not prime. The curve is singular.

### curve_point_count_legendre

`curve_point_count_legendre(a, b, p)`

**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.

**Result:** A real number that holds the whole number of points.

**It fails when:** An input is outside its limits, for example `p` is not prime. The curve is singular.

### curve_point_count_bsgs

`curve_point_count_bsgs(a, b, p)`

**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

**Inputs:**
- `a` of y^2 = x^3 + a x + b: a whole number, no unit.
- `b` of y^2 = x^3 + a x + b: a whole number, no unit.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.

**Result:** A real number that holds the whole number of points.

**It fails when:** An input is outside its limits, for example `p` is not prime. The curve is singular.

### frobenius_trace

`frobenius_trace(p, count)`

**In plain words:** Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.

**Inputs:**
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `count`, the number of points: a whole number from 0 to 2^53.

**Result:** A real number that holds a whole number.

**It fails when:** The trace is larger than 2 sqrt(p) in size, or `p` is not prime.

### sato_tate_angle

`sato_tate_angle(a_p, p)`

**In plain words:** Gives the angle whose cosine is a_p / (2 sqrt(p)). Over many primes these angles follow the Sato-Tate law.

**Inputs:**
- `a_p`, the Frobenius trace: a whole number.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.

**Result:** A real number in radians, from 0 to pi.

**It fails when:** The trace is larger than 2 sqrt(p) in size, or `p` is not prime.

### euler_factor

`euler_factor(a_p, p, good, s)`

**In plain words:** Gives the local factor of the L-series at the prime p and the real number s.

**Inputs:**
- `a_p`, the Frobenius trace: a whole number.
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.
- `good`: 1 for a prime of good reduction, 0 for a bad prime.
- `s`, a finite real number.

**Result:** A real number, no unit.

**It fails when:** `s` is not finite, or `p` is not prime.

### curve_point_count_work_len

`curve_point_count_work_len(p)`

**In plain words:** Gives the number of 64-bit values of work memory that the point count needs for the prime p. The R functions allocate this memory for you.

**Inputs:**
- `p`, the prime that sizes the field: a whole number from 0 to 2^53. A prime is needed.

**Result:** A real number that holds a whole number.

**It fails when:** It does not fail.

### curve_is_prime

`curve_is_prime(n)`

**In plain words:** Tells if a whole number is prime.

**Inputs:**
- `n`, a whole number from 0 to 2^53.

**Result:** `TRUE` for a prime, else `FALSE`.

**It fails when:** It does not fail.

### l_coefficients

`l_coefficients(ap, bad)`

**In plain words:** Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i.

**Inputs:**
- `ap`, the traces at the indices 1 to n: a vector of whole numbers.
- `bad`, a vector as long as `ap`: 1 for a bad prime, else 0.

**Result:** A vector of n real numbers that hold whole numbers.

**It fails when:** A flag of `bad` is not 0 or 1.

### l_series

`l_series(coeffs, s)`

**In plain words:** Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.

**Inputs:**
- `coeffs`, the coefficients a(1) to a(n): a vector of whole numbers.
- `s`, a finite real number.

**Result:** A list with `value` and `tail_bound`, two real numbers.

**It fails when:** `s` is not finite or `coeffs` is empty.

### l_value_at_1

`l_value_at_1(coeffs, conductor, root_number)`

**In plain words:** Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).

**Inputs:**
- `coeffs`, the coefficients a(1) to a(n): a vector of whole numbers.
- `conductor`, the conductor of the curve: a whole number above 0.
- `root_number`: 1 or -1.

**Result:** A list with `value` and `tail_bound`, two real numbers.

**It fails when:** The root number is not 1 or -1, or the conductor is 0.

## Release notes

- Unreleased: first version of the R package.

## Source

The source folder is https://github.com/ricemath/ricemath-elliptic-modular/tree/main/r

## Batch calls

The C batch functions take caller-owned double buffers, lengths and a first-error index.
The R interface currently exposes their scalar functions:

| Function | Reason |
| --- | --- |
| `ellipe_batch` | the other languages get the batch calls with a later task |
| `ellipk_batch` | the other languages get the batch calls with a later task |
| `nome_batch` | the other languages get the batch calls with a later task |
| `parameter_from_nome_batch` | the other languages get the batch calls with a later task |


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.


Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
