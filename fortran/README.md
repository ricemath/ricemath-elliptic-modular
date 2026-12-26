# ricemath-elliptic-modular for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

## What it does

This Fortran module calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
You give a function numbers. It gives back the value and a status. The status is 0 when all is well, or a number that tells you what is wrong.

## Install

The module is in no package registry. You build it from the source.
You need `gfortran`, `fpm` (the Fortran Package Manager), Git and Rust (with `cargo`). This page is tested on Linux only.

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular
cargo build --release -p ricemath-elliptic-modular-capi
cd fortran
fpm build --link-flag "$PWD/../target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm"
```

To use the module in your own `fpm` project, add this to your `fpm.toml`. Use the real path of your clone:

```toml
[dependencies]
ricemath_elliptic = { path = "/path/to/ricemath-elliptic-modular/fortran" }
```

Then link your program with `libricemath_elliptic_modular_capi.a`, `-ldl`, `-lpthread` and `-lm`, as in the command above.

## Example

This finds the time of one swing of a pendulum that is 1 m long and starts at 90 degrees.

```fortran
program swing
  use ricemath_elliptic
  implicit none
  real(dp) :: m, k, period, sn, cn, dn
  type(sn_cn_dn_t) :: v
  integer :: status
  real(dp), parameter :: pi = 3.14159265358979323846_dp

  m = sin(pi / 4)**2
  call ellipk(m, k, status)
  period = 4 * sqrt(1 / 9.81_dp) * k
  print '(f0.6,a)', period, ' s'

  call jacobi_sn_cn_dn(0.5_dp, m, v, status)
  sn = v%sn
  cn = v%cn
  dn = v%dn
  print '(3(a,f8.6))', 'sn=', sn, ' cn=', cn, ' dn=', dn
end program swing
```

The output is:

```text
2.367842 s
sn=0.470750 cn=0.882266 dn=0.942972
```

## How to read an error

Every function ends with the argument `status`. A program that gives a bad input does not stop. The function sets `status` to a number that is not 0, and the output value is not set.
Test `status` after each call:

```fortran
call ellipk(2.0_dp, k, status)
if (status /= 0) print '(2a)', 'error: ', error_name(status)
```

`error_name(status)` gives the kind as text:

- `invalid_input`: the input is not allowed.
- `unsupported`: the input is valid, but this library does not compute it.
- `no_value`: there is no finite answer.
- `no_convergence`: the calculation did not settle.

The names `ELLIPTIC_OK`, `ELLIPTIC_INVALID_INPUT`, `ELLIPTIC_UNSUPPORTED`, `ELLIPTIC_NO_VALUE` and `ELLIPTIC_NO_CONVERGENCE` give the numbers of the status.

## Inputs and results

- Each function is a subroutine. The last two arguments are the result `out` and the `status`.
- Real numbers are `real(dp)` (double precision). The names that end in `_f32` take `real(sp)` and `complex(sp)` (single precision) and are less accurate.
- A complex input is a Fortran `complex(dp)`, for example `(0.3_dp, 0.2_dp)`.
- Angles are in radians. The other inputs and results have no unit.
- The parameter `m` is the square of the modulus `k`.
- A function that gives more than one value returns a derived type, for example `sn_cn_dn_t` with the parts `sn`, `cn` and `dn`, or `theta_t` with `theta1` to `theta4`.
- `reduce_tau` returns `reduced_t` with the parts `tau`, `a`, `b`, `c`, `d` and `eta_root`. Give that value to `automorphy_factor`.
- `theta_q_max()` gives the largest size of `q` for the theta functions. `reduce_max_steps()` gives the step limit of `reduce_tau`. `version()` gives the version of the C library.

## Complete elliptic integrals

### ellipk

`call ellipk(m, out, status)`, and `ellipk_f32` in single precision.

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

### ellipe

`call ellipe(m, out, status)`, and `ellipe_f32` in single precision.

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

## Nome

### nome

`call nome(m, out, status)`, and `nome_f32` in single precision.

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

### parameter_from_nome

`call parameter_from_nome(q, out, status)`, and `parameter_from_nome_f32` in single precision.

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

## Real Jacobi functions

### jacobi_sn_cn_dn

`call jacobi_sn_cn_dn(u, m, out, status)`, and `jacobi_sn_cn_dn_f32` in single precision.

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

### jacobi_sn

`call jacobi_sn(u, m, out, status)`, and `jacobi_sn_f32` in single precision.

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_cn

`call jacobi_cn(u, m, out, status)`, and `jacobi_cn_f32` in single precision.

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_dn

`call jacobi_dn(u, m, out, status)`, and `jacobi_dn_f32` in single precision.

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_am

`call jacobi_am(u, m, out, status)`, and `jacobi_am_f32` in single precision.

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

## Complex Jacobi functions

### jacobi_sn_cn_dn_complex

`call jacobi_sn_cn_dn_complex(z, m, out, status)`, and `jacobi_sn_cn_dn_complex_f32` in single precision.

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

### jacobi_sn_complex

`call jacobi_sn_complex(z, m, out, status)`, and `jacobi_sn_complex_f32` in single precision.

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_cn_complex

`call jacobi_cn_complex(z, m, out, status)`, and `jacobi_cn_complex_f32` in single precision.

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_dn_complex

`call jacobi_dn_complex(z, m, out, status)`, and `jacobi_dn_complex_f32` in single precision.

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

## Theta functions

### theta1

`call theta1(z, q, out, status)`, and `theta1_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta2

`call theta2(z, q, out, status)`, and `theta2_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta3

`call theta3(z, q, out, status)`, and `theta3_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta4

`call theta4(z, q, out, status)`, and `theta4_f32` in single precision.

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

## Modular functions

### dedekind_eta

`call dedekind_eta(tau, out, status)`, and `dedekind_eta_f32` in single precision.

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e4

`call eisenstein_e4(tau, out, status)`, and `eisenstein_e4_f32` in single precision.

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e6

`call eisenstein_e6(tau, out, status)`, and `eisenstein_e6_f32` in single precision.

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### modular_discriminant

`call modular_discriminant(tau, out, status)`, and `modular_discriminant_f32` in single precision.

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### klein_j

`call klein_j(tau, out, status)`, and `klein_j_f32` in single precision.

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

## Modular group

### reduce_tau

`call reduce_tau(tau, out, status)`, and `reduce_tau_f32` in single precision.

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

### automorphy_factor

`call automorphy_factor(r, tau, out, status)`, and `automorphy_factor_f32` in single precision.

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Inputs:**
- `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.

**Result:** A complex number.

**It fails when:** It does not return an error.

## Additional functions

### carlson_rf

`call carlson_rf(x, y, z, out, status)`, and `carlson_rf_f32` in single precision.

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rd

`call carlson_rd(x, y, z, out, status)`, and `carlson_rd_f32` in single precision.

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rc

`call carlson_rc(x, y, out, status)`, and `carlson_rc_f32` in single precision.

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rj

`call carlson_rj(x, y, z, p, out, status)`, and `carlson_rj_f32` in single precision.

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rg

`call carlson_rg(x, y, z, out, status)`, and `carlson_rg_f32` in single precision.

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipf

`call ellipf(phi, m, out, status)`, and `ellipf_f32` in single precision.

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipe_incomplete

`call ellipe_incomplete(phi, m, out, status)`, and `ellipe_incomplete_f32` in single precision.

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi

`call ellippi(n, m, out, status)`, and `ellippi_f32` in single precision.

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi_incomplete

`call ellippi_incomplete(n, phi, m, out, status)`, and `ellippi_incomplete_f32` in single precision.

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_sn_cn_dn_any_m

`call jacobi_sn_cn_dn_any_m(u, m, out, status)`, and `jacobi_sn_cn_dn_any_m_f32` in single precision.

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_sn_any_m

`call jacobi_sn_any_m(u, m, out, status)`, and `jacobi_sn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_cn_any_m

`call jacobi_cn_any_m(u, m, out, status)`, and `jacobi_cn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_dn_any_m

`call jacobi_dn_any_m(u, m, out, status)`, and `jacobi_dn_any_m_f32` in single precision.

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_arcsn

`call jacobi_arcsn(x, m, out, status)`, and `jacobi_arcsn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arccn

`call jacobi_arccn(x, m, out, status)`, and `jacobi_arccn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arcdn

`call jacobi_arcdn(x, m, out, status)`, and `jacobi_arcdn_f32` in single precision.

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_epsilon

`call jacobi_epsilon(u, m, out, status)`, and `jacobi_epsilon_f32` in single precision.

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_zeta

`call jacobi_zeta(u, m, out, status)`, and `jacobi_zeta_f32` in single precision.

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### eisenstein_e2

`call eisenstein_e2(tau, out, status)`, and `eisenstein_e2_f32` in single precision.

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Inputs:**
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g2

`call weierstrass_g2(tau, out, status)`, and `weierstrass_g2_f32` in single precision.

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Inputs:**
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g3

`call weierstrass_g3(tau, out, status)`, and `weierstrass_g3_f32` in single precision.

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Inputs:**
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p

`call weierstrass_p(z, tau, out, status)`, and `weierstrass_p_f32` in single precision.

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**Inputs:**
- `z` (complex(dp), none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p_prime

`call weierstrass_p_prime(z, tau, out, status)`, and `weierstrass_p_prime_f32` in single precision.

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**Inputs:**
- `z` (complex(dp), none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_zeta

`call weierstrass_zeta(z, tau, out, status)`, and `weierstrass_zeta_f32` in single precision.

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**Inputs:**
- `z` (complex(dp), none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_sigma

`call weierstrass_sigma(z, tau, out, status)`, and `weierstrass_sigma_f32` in single precision.

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**Inputs:**
- `z` (complex(dp), none): Both parts finite; lattice points give zero.
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta1_prime

`call theta1_prime(z, q, out, status)`, and `theta1_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (complex(dp), none): Both parts finite.
- `q` (complex(dp), none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta2_prime

`call theta2_prime(z, q, out, status)`, and `theta2_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (complex(dp), none): Both parts finite.
- `q` (complex(dp), none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta3_prime

`call theta3_prime(z, q, out, status)`, and `theta3_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (complex(dp), none): Both parts finite.
- `q` (complex(dp), none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta4_prime

`call theta4_prime(z, q, out, status)`, and `theta4_prime_f32` in single precision.

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (complex(dp), none): Both parts finite.
- `q` (complex(dp), none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta_tau

`call theta_tau(z, tau, out, status)`, and `theta_tau_f32` in single precision.

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**Inputs:**
- `z` (complex(dp), none): Both parts finite.
- `tau` (complex(dp), none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

## Release notes

- Unreleased: first version of the Fortran module.

## Source

The source folder is https://github.com/ricemath/ricemath-elliptic-modular/tree/main/fortran

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change. The module `ricemath_elliptic_uncertain` has a derived type `measured`
(`value`, `std_dev`) and a generic interface with the plain name of each procedure; the plain
procedures stay specific procedures of it.

```fortran
call ellipk(0.5_dp, k, status)                           ! plain
call ellipk(measured(0.5_dp, 0.002_dp), r, status)       ! uncertain: r%value, r%std_dev, r%gradient
```

An optional last argument `corr` is the correlation matrix. Read `r%note` (0: nothing to report;
kind `note_kind(r%note)` 1 near_limit, 2 unavailable) and `note_text(r%note)`. A near_limit call has
status 0. The test `fortran/test/uncertain.f90` replays `tests/data/uncertain_reference.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
