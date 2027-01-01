# ricemath-elliptic-modular, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

This page is for MATLAB and Octave. Every call is `ricemath.ellipticmodular.<function>`.

## Install

Build from a checkout of this repository; MATLAB and Octave use the source files directly.

- **Version:** 0.1.2 (it matches `Cargo.toml`).
- **Octave:** 8 or newer. It is built and tested on Linux.
- **MATLAB:** a MEX file that you build from the same sources. No MATLAB licence was available, so MATLAB is not tested.
- **Tools to build:** Rust, Python 3 (only to make metadata, not needed at run time), and `mkoctfile` for Octave.

Run these commands from the root of the checkout:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ellipticmodular_mex.mex
```

The import line, for Octave and for MATLAB, is:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

For MATLAB, build the MEX file with `mex` as the Technical notes show.

## Quick start

This program gets results. It also ends with one error. The checkout paths must be on the path first.

```matlab
% Typical calls through the MATLAB/Octave C-library binding.
% Copyright (c) 2026 Kevin J. Rice
fprintf('ellipk: %.12g\n', ricemath.ellipticmodular.ellipk(0.5));
fprintf('nome: %.12g\n', ricemath.ellipticmodular.nome(0.5));
values = ricemath.ellipticmodular.jacobi_sn_cn_dn(0.3, 0.5);
fprintf('jacobi_sn_cn_dn: %.12g %.12g %.12g\n', values.sn, values.cn, values.dn);
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0);
value = ricemath.ellipticmodular.theta3(z, q);
fprintf('theta3: %.12g %.12g\n', value.re, value.im);
value = ricemath.ellipticmodular.klein_j(struct('re', 0, 'im', 1));
fprintf('klein_j: %.12g %.12g\n', value.re, value.im);
[result, err] = ricemath_ellipticmodular_call('ellipk', 1);
assert(isempty(result));
fprintf('ellipk error: %.12g %s\n', err.status, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
ellipk: 1.8540746773
nome: 0.0432139182638
jacobi_sn_cn_dn: 0.293412733168 0.955985861828 0.978240504174
theta3: 1.18805937891 -0.0157397187946
klein_j: 1728 0
ellipk error: 3 no_value
```

This second program shows how to catch an error. The call `ellipk(1)` has no finite value, so it throws an error with an identifier.

```matlab
try
  ricemath.ellipticmodular.ellipk(1);
catch err
  fprintf('%s\n', err.identifier);
end
```

<!-- example output -->
```text
ricemath:ellipticmodular:no_value
```

## Functions

All calls use `ricemath.ellipticmodular.<function>`. The table gives every public
wrapper. In the C column, `rm_elliptic_` is the export prefix; every numerical
export also has an `_f32` variant. Inputs are dense real `double` arrays by
default. Any `single` input or floating struct field selects f32 for the entire
call; floating outputs then have type `single`. Use a consistent precision to
avoid conversion. Integer reduction fields retain `int64` and `uint8`.

Complex inputs and outputs are scalar structs with real array fields `re, im`,
not MATLAB native complex arrays. A Jacobi tuple has fields `sn, cn, dn`;
complex tuples contain complex structs in those fields. A reduced result has
`tau` (complex struct), `a, b, c, d` (`int64` arrays) and `eta_root` (`uint8`).
`theta_tau` returns complex fields `theta1, theta2, theta3, theta4`.
Inputs and struct fields broadcast singleton dimensions; incompatible shapes
throw. Outputs have the broadcast shape, including empty dimensions.
All quantities are dimensionless; `phi` and theta arguments use radians.
The elliptic parameter is `m = k^2`. See [C API](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) for domains and conventions.

The first table is the index of all public calls. Each function of the root of the Rust crate has its own section after it. The other calls (for example the Weierstrass, Carlson and `_any_m` calls) have only the table row.

| C export (double) | MATLAB call | Arguments | Result / fields |
|---|---|---|---|
| `rm_elliptic_automorphy_factor` | `ricemath.ellipticmodular.automorphy_factor(r, tau)` | `r` reduced struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_carlson_rc` | `ricemath.ellipticmodular.carlson_rc(x, y)` | `x` real array, `y` real array | Real array |
| `rm_elliptic_carlson_rd` | `ricemath.ellipticmodular.carlson_rd(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rf` | `ricemath.ellipticmodular.carlson_rf(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rg` | `ricemath.ellipticmodular.carlson_rg(x, y, z)` | `x` real array, `y` real array, `z` complex struct | Real array |
| `rm_elliptic_carlson_rj` | `ricemath.ellipticmodular.carlson_rj(x, y, z, p)` | `x` real array, `y` real array, `z` complex struct, `p` real array | Real array |
| `rm_elliptic_dedekind_eta` | `ricemath.ellipticmodular.dedekind_eta(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e2` | `ricemath.ellipticmodular.eisenstein_e2(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e4` | `ricemath.ellipticmodular.eisenstein_e4(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_eisenstein_e6` | `ricemath.ellipticmodular.eisenstein_e6(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_ellipe` | `ricemath.ellipticmodular.ellipe(m)` | `m` real array | Real array |
| `rm_elliptic_ellipe_incomplete` | `ricemath.ellipticmodular.ellipe_incomplete(phi, m)` | `phi` real array, `m` real array | Real array |
| `rm_elliptic_ellipf` | `ricemath.ellipticmodular.ellipf(phi, m)` | `phi` real array, `m` real array | Real array |
| `rm_elliptic_ellipk` | `ricemath.ellipticmodular.ellipk(m)` | `m` real array | Real array |
| `rm_elliptic_ellippi` | `ricemath.ellipticmodular.ellippi(n, m)` | `n` real array, `m` real array | Real array |
| `rm_elliptic_ellippi_incomplete` | `ricemath.ellipticmodular.ellippi_incomplete(n, phi, m)` | `n` real array, `phi` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_am` | `ricemath.ellipticmodular.jacobi_am(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arccn` | `ricemath.ellipticmodular.jacobi_arccn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arcdn` | `ricemath.ellipticmodular.jacobi_arcdn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_arcsn` | `ricemath.ellipticmodular.jacobi_arcsn(x, m)` | `x` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn` | `ricemath.ellipticmodular.jacobi_cn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn_any_m` | `ricemath.ellipticmodular.jacobi_cn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_cn_complex` | `ricemath.ellipticmodular.jacobi_cn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_dn` | `ricemath.ellipticmodular.jacobi_dn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_dn_any_m` | `ricemath.ellipticmodular.jacobi_dn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_dn_complex` | `ricemath.ellipticmodular.jacobi_dn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_epsilon` | `ricemath.ellipticmodular.jacobi_epsilon(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn` | `ricemath.ellipticmodular.jacobi_sn(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn_any_m` | `ricemath.ellipticmodular.jacobi_sn_any_m(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_jacobi_sn_cn_dn` | `ricemath.ellipticmodular.jacobi_sn_cn_dn(u, m)` | `u` real array, `m` real array | `sn, cn, dn` |
| `rm_elliptic_jacobi_sn_cn_dn_any_m` | `ricemath.ellipticmodular.jacobi_sn_cn_dn_any_m(u, m)` | `u` real array, `m` real array | `sn, cn, dn` |
| `rm_elliptic_jacobi_sn_cn_dn_complex` | `ricemath.ellipticmodular.jacobi_sn_cn_dn_complex(z, m)` | `z` complex struct, `m` real array | `sn, cn, dn` each with `re, im` |
| `rm_elliptic_jacobi_sn_complex` | `ricemath.ellipticmodular.jacobi_sn_complex(z, m)` | `z` complex struct, `m` real array | Complex struct: `re, im` |
| `rm_elliptic_jacobi_zeta` | `ricemath.ellipticmodular.jacobi_zeta(u, m)` | `u` real array, `m` real array | Real array |
| `rm_elliptic_klein_j` | `ricemath.ellipticmodular.klein_j(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_modular_discriminant` | `ricemath.ellipticmodular.modular_discriminant(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_nome` | `ricemath.ellipticmodular.nome(m)` | `m` real array | Real array |
| `rm_elliptic_parameter_from_nome` | `ricemath.ellipticmodular.parameter_from_nome(q)` | `q` real array | Real array |
| `rm_elliptic_reduce_tau` | `ricemath.ellipticmodular.reduce_tau(tau)` | `tau` complex struct | `tau.re, tau.im, a, b, c, d, eta_root` |
| `rm_elliptic_theta1` | `ricemath.ellipticmodular.theta1(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta1_prime` | `ricemath.ellipticmodular.theta1_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta2` | `ricemath.ellipticmodular.theta2(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta2_prime` | `ricemath.ellipticmodular.theta2_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta3` | `ricemath.ellipticmodular.theta3(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta3_prime` | `ricemath.ellipticmodular.theta3_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta4` | `ricemath.ellipticmodular.theta4(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta4_prime` | `ricemath.ellipticmodular.theta4_prime(z, q)` | `z` complex struct, `q` complex struct | Complex struct: `re, im` |
| `rm_elliptic_theta_tau` | `ricemath.ellipticmodular.theta_tau(z, tau)` | `z` complex struct, `tau` complex struct | `theta1, theta2, theta3, theta4`, each with `re, im` |
| `rm_elliptic_version` | `ricemath.ellipticmodular.version()` | None | Version character vector |
| `rm_elliptic_weierstrass_g2` | `ricemath.ellipticmodular.weierstrass_g2(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_g3` | `ricemath.ellipticmodular.weierstrass_g3(tau)` | `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_p` | `ricemath.ellipticmodular.weierstrass_p(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_p_prime` | `ricemath.ellipticmodular.weierstrass_p_prime(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_sigma` | `ricemath.ellipticmodular.weierstrass_sigma(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_weierstrass_zeta` | `ricemath.ellipticmodular.weierstrass_zeta(z, tau)` | `z` complex struct, `tau` complex struct | Complex struct: `re, im` |
| `rm_elliptic_curve_discriminant` | `ricemath.ellipticmodular.curve_discriminant(a, b)` | `a` integer array, `b` integer array | Integer array |
| `rm_elliptic_curve_j_invariant` | `ricemath.ellipticmodular.curve_j_invariant(a, b)` | `a` integer array, `b` integer array | Real array |
| `rm_elliptic_curve_j_invariant_fraction` | `ricemath.ellipticmodular.curve_j_invariant_fraction(a, b)` | `a` integer array, `b` integer array | Struct: `num, den` |
| `rm_elliptic_curve_is_on_curve` | `ricemath.ellipticmodular.curve_is_on_curve(a, b, p, pt)` | `a` integer array, `b` integer array, `p` integer array, `pt` struct | Integer array |
| `rm_elliptic_curve_neg` | `ricemath.ellipticmodular.curve_neg(a, b, p, pt)` | `a` integer array, `b` integer array, `p` integer array, `pt` struct | Struct: `infinity, x, y` |
| `rm_elliptic_curve_add` | `ricemath.ellipticmodular.curve_add(a, b, p, p1, p2)` | `a` integer array, `b` integer array, `p` integer array, `p1` struct, `p2` struct | Struct: `infinity, x, y` |
| `rm_elliptic_curve_double` | `ricemath.ellipticmodular.curve_double(a, b, p, pt)` | `a` integer array, `b` integer array, `p` integer array, `pt` struct | Struct: `infinity, x, y` |
| `rm_elliptic_curve_scalar_mul` | `ricemath.ellipticmodular.curve_scalar_mul(a, b, p, pt, k)` | `a` integer array, `b` integer array, `p` integer array, `pt` struct, `k` integer array | Struct: `infinity, x, y` |
| `rm_elliptic_curve_point_count_legendre` | `ricemath.ellipticmodular.curve_point_count_legendre(a, b, p)` | `a` integer array, `b` integer array, `p` integer array | Integer array |
| `rm_elliptic_frobenius_trace` | `ricemath.ellipticmodular.frobenius_trace(p, count)` | `p` integer array, `count` integer array | Integer array |
| `rm_elliptic_sato_tate_angle` | `ricemath.ellipticmodular.sato_tate_angle(a_p, p)` | `a_p` integer array, `p` integer array | Real array |
| `rm_elliptic_euler_factor` | `ricemath.ellipticmodular.euler_factor(a_p, p, good, s)` | `a_p` integer array, `p` integer array, `good` integer array, `s` real array | Real array |


| `rm_elliptic_curve_is_prime` | `ricemath.ellipticmodular.curve_is_prime(n)` | Unsigned integer array | `int32` array: 1 for prime, 0 otherwise |
| `rm_elliptic_curve_point_count` | `ricemath.ellipticmodular.curve_point_count(a, b, p)` | Signed `a, b`, unsigned `p`; broadcast arrays | `uint64` counts, scratch allocated internally |
| `rm_elliptic_curve_point_count_bsgs` | `ricemath.ellipticmodular.curve_point_count_bsgs(a, b, p)` | Signed `a, b`, unsigned `p`; broadcast arrays | `uint64` counts, scratch allocated internally |
| `rm_elliptic_curve_point_count_work_len` | `ricemath.ellipticmodular.curve_point_count_work_len(p)` | Unsigned integer array | `uint64` number of scratch values |
| `rm_elliptic_l_coefficients` | `ricemath.ellipticmodular.l_coefficients(ap, bad)` | Equal-length integer vectors; `bad` flags are 0 or 1 | `int64` coefficients, same shape as `ap` |
| `rm_elliptic_l_series` | `ricemath.ellipticmodular.l_series(coeffs, s)` | Integer coefficient vector, real scalar `s` | Double struct: `value, tail_bound` |
| `rm_elliptic_l_value_at_1` | `ricemath.ellipticmodular.l_value_at_1(coeffs, conductor, root_number)` | Integer coefficient vector, unsigned scalar conductor, root number +1 or -1 | Double struct: `value, tail_bound` |
| `rm_elliptic_reduce_max_steps` | `ricemath.ellipticmodular.reduce_max_steps()` | None | `uint64` reduction step limit |
| `rm_elliptic_theta_q_max` | `ricemath.ellipticmodular.theta_q_max()` | None | Double maximum theta nome modulus |

`version()` maps to the C string export and has no precision variant.
C helpers `rm_elliptic_error_kind` and `rm_elliptic_error_kind_name` have no public wrappers.
The gateway uses the error helpers internally; its `functions` command is
introspection, not a numerical wrapper.

Use `int64` for signed integer inputs and `uint64` for unsigned integer inputs
that exceed the exact range of double. Double and single integer inputs must be
finite exact integers within the supported conversion range. Unsigned arguments
reject negative inputs. These nine calls have no f32 variant.

The three `l_` calls consume vectors as sequences; they do not broadcast them.
The vector length supplies the C length arguments. `l_coefficients` uses index
`p` for the trace at prime `p`; entries at composite indices are ignored, and
`bad(p)` marks bad reduction. Its output has one coefficient per input entry.
`l_series` and `l_value_at_1` return scalar structs, with the C tail bound.
Point-count calls allocate and free their own work buffers for each curve.

Sections of the main functions:

[`dedekind_eta`](#dedekind_eta) | [`eisenstein_e4`](#eisenstein_e4) | [`eisenstein_e6`](#eisenstein_e6) | [`ellipe`](#ellipe) | [`ellipk`](#ellipk) | [`jacobi_am`](#jacobi_am) | [`jacobi_cn`](#jacobi_cn) | [`jacobi_cn_complex`](#jacobi_cn_complex) | [`jacobi_dn`](#jacobi_dn) | [`jacobi_dn_complex`](#jacobi_dn_complex) | [`jacobi_sn`](#jacobi_sn) | [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) | [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) | [`jacobi_sn_complex`](#jacobi_sn_complex) | [`klein_j`](#klein_j) | [`modular_discriminant`](#modular_discriminant) | [`nome`](#nome) | [`parameter_from_nome`](#parameter_from_nome) | [`reduce_tau`](#reduce_tau) | [`theta1`](#theta1) | [`theta2`](#theta2) | [`theta3`](#theta3) | [`theta4`](#theta4)

### `dedekind_eta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:** `r = ricemath.ellipticmodular.dedekind_eta(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.1, 'im', 1.2);
value = ricemath.ellipticmodular.dedekind_eta(tau);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.72984435938 0.01888319252
```

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `eisenstein_e4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:** `r = ricemath.ellipticmodular.eisenstein_e4(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.1, 'im', 1.2);
value = ricemath.ellipticmodular.eisenstein_e4(tau);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
1.1033848974 0.0755580232046
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `eisenstein_e6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:** `r = ricemath.ellipticmodular.eisenstein_e6(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.1, 'im', 1.2);
value = ricemath.ellipticmodular.eisenstein_e6(tau);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.781840910814 -0.161937104178
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:** `r = ricemath.ellipticmodular.ellipe(m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | real array | none | the parameter | a real number. It must be a finite number and not more than 1. |

**Result:** a real array with the broadcast shape of the inputs. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `m` is not finite or is more than 1. It can fail when the iteration does not settle. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.ellipe(0.5));
```

<!-- example output -->
```text
1.35064388105
```

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:** `r = ricemath.ellipticmodular.ellipk(m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | real array | none | the parameter | a real number. It must be a finite number and not more than 1. |

**Result:** a real array with the broadcast shape of the inputs. A real number greater than 0. It is pi/2 when `m` is 0.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.ellipk(0.5));
```

<!-- example output -->
```text
1.8540746773
```

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `jacobi_am`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:** `r = ricemath.ellipticmodular.jacobi_am(u, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real array | none | the argument | any finite real number. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number, in radians.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.jacobi_am(0.3, 0.5));
```

<!-- example output -->
```text
0.29779474913
```

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `jacobi_cn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:** `r = ricemath.ellipticmodular.jacobi_cn(u, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real array | none | the argument | any finite real number. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number from -1 to 1.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.jacobi_cn(0.3, 0.5));
```

<!-- example output -->
```text
0.955985861828
```

**Method:** It uses the descending Landen transformation.

### `jacobi_cn_complex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:** `r = ricemath.ellipticmodular.jacobi_cn_complex(z, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
value = ricemath.ellipticmodular.jacobi_cn_complex(z, 0.5);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.984916829945 -0.0197016857696
```

**Method:** It takes cn from the joined complex values.

### `jacobi_dn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:** `r = ricemath.ellipticmodular.jacobi_dn(u, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real array | none | the argument | any finite real number. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number. It is never less than the square root of 1 - `m`.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.jacobi_dn(0.3, 0.5));
```

<!-- example output -->
```text
0.978240504174
```

**Method:** It uses the descending Landen transformation.

### `jacobi_dn_complex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:** `r = ricemath.ellipticmodular.jacobi_dn_complex(z, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
value = ricemath.ellipticmodular.jacobi_dn_complex(z, 0.5);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.992437442216 -0.00977619397824
```

**Method:** It takes dn from the joined complex values.

### `jacobi_sn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:** `r = ricemath.ellipticmodular.jacobi_sn(u, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real array | none | the argument | any finite real number. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number from -1 to 1.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.jacobi_sn(0.3, 0.5));
```

<!-- example output -->
```text
0.293412733168
```

**Method:** It uses the descending Landen transformation.

### `jacobi_sn_cn_dn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:** `r = ricemath.ellipticmodular.jacobi_sn_cn_dn(u, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real array | none | the argument | any finite real number. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a struct with fields `sn`, `cn`, `dn` (real arrays). Three real numbers: sn, cn and dn.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
values = ricemath.ellipticmodular.jacobi_sn_cn_dn(0.3, 0.5);
fprintf('%.12g %.12g %.12g\n', values.sn, values.cn, values.dn);
```

<!-- example output -->
```text
0.293412733168 0.955985861828 0.978240504174
```

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `jacobi_sn_cn_dn_complex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:** `r = ricemath.ellipticmodular.jacobi_sn_cn_dn_complex(z, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a struct with fields `sn`, `cn`, `dn`; each is a struct with fields `re`, `im`. Three complex numbers: sn, cn and dn.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
values = ricemath.ellipticmodular.jacobi_sn_cn_dn_complex(z, 0.5);
for name = {'sn', 'cn', 'dn'}
  part = values.(name{1});
  fprintf('%.12g %.12g\n', part.re, part.im);
end
```

<!-- example output -->
```text
0.199474435413 0.0972782394522
0.984916829945 -0.0197016857696
0.992437442216 -0.00977619397824
```

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `jacobi_sn_complex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:** `r = ricemath.ellipticmodular.jacobi_sn_complex(z, m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
value = ricemath.ellipticmodular.jacobi_sn_complex(z, 0.5);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.199474435413 0.0972782394522
```

**Method:** It takes sn from the joined complex values.

### `klein_j`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:** `r = ricemath.ellipticmodular.klein_j(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number. It is 1728 at `tau` = i.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.1, 'im', 1.2);
value = ricemath.ellipticmodular.klein_j(tau);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
2352.65426118 -1038.50945325
```

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `modular_discriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:** `r = ricemath.ellipticmodular.modular_discriminant(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.1, 'im', 1.2);
value = ricemath.ellipticmodular.modular_discriminant(tau);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.000427879467431 0.000305991294075
```

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:** `r = ricemath.ellipticmodular.nome(m)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | real array | none | the parameter | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `m` is not a number from 0 to 1. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.nome(0.5));
```

<!-- example output -->
```text
0.0432139182638
```

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `parameter_from_nome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:** `r = ricemath.ellipticmodular.parameter_from_nome(q)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real array | none | the nome | a real number from 0 to 1, including both. |

**Result:** a real array with the broadcast shape of the inputs. A real number `m` from 0 to 1.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `q` is not a number from 0 to 1. It can fail when the iteration does not settle. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.ellipticmodular.parameter_from_nome(0.1));
```

<!-- example output -->
```text
0.802403298218
```

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `reduce_tau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:** `r = ricemath.ellipticmodular.reduce_tau(tau)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | scalar struct, real fields `re`, `im` | none | a complex number | a finite number. Its imaginary part must be greater than 0. |

**Result:** a struct. `tau` is a struct with real fields `re`, `im`. `a`, `b`, `c`, `d` are `int64` arrays. `eta_root` is a `uint8` array. A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type. Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
tau = struct('re', 0.3, 'im', 0.4);
r = ricemath.ellipticmodular.reduce_tau(tau);
fprintf('%.12g %.12g\n', r.tau.re, r.tau.im);
fprintf('%d %d %d %d %d\n', r.a, r.b, r.c, r.d, r.eta_root);
```

<!-- example output -->
```text
-0.2 1.6
1 -1 1 0 22
```

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:** `r = ricemath.ellipticmodular.theta1(z, q)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `q` | scalar struct, real fields `re`, `im` | none | the nome | a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`). |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0.0);
value = ricemath.ellipticmodular.theta1(z, q);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.217920792471 0.107583825666
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:** `r = ricemath.ellipticmodular.theta2(z, q)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `q` | scalar struct, real fields `re`, `im` | none | the nome | a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`). |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0.0);
value = ricemath.ellipticmodular.theta2(z, q);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
1.1174837322 -0.0243155833403
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:** `r = ricemath.ellipticmodular.theta3(z, q)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `q` | scalar struct, real fields `re`, `im` | none | the nome | a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`). |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0.0);
value = ricemath.ellipticmodular.theta3(z, q);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
1.18805937891 -0.0157397187946
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:** `r = ricemath.ellipticmodular.theta4(z, q)`

**Inputs:** (singleton sizes broadcast; one `single` input makes the whole call `single`)

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | scalar struct, real fields `re`, `im` | none | a complex number | both parts must be finite. |
| `q` | scalar struct, real fields `re`, `im` | none | the nome | a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`). |

**Result:** a struct with fields `re`, `im` (real arrays). A complex number.

**Errors:** the call throws `ricemath:ellipticmodular:<kind>` (see [Errors](#errors)). Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input. A wrong class or shape throws `ricemath:ellipticmodular:invalid_input`.

**Example:**

```matlab
z = struct('re', 0.2, 'im', 0.1);
q = struct('re', 0.1, 'im', 0.0);
value = ricemath.ellipticmodular.theta4(z, q);
fprintf('%.12g %.12g\n', value.re, value.im);
```

<!-- example output -->
```text
0.81224189724 0.0156218565215
```

**Method:** It adds the terms of its series until the next term is too small to matter.

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change.

Any argument of a real function can be a scalar struct with the fields `value` and `std_dev`, mixed with plain numbers.

```matlab
k = ricemath.ellipticmodular.ellipk(0.5);                                   % plain call
r = ricemath.ellipticmodular.ellipk(struct('value', 0.5, 'std_dev', 0.01)); % uncertain call
% r.value, r.std_dev, r.gradient, r.unavailable
```

- The inputs count as independent. Where they are not, use the gradient with your own correlation.
- A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.
- When the nominal value plus or minus 2 standard deviations leaves the range of an input, the call uses `warning` with the identifier `ricemath:ellipticmodular:near_limit`.
- An output with no uncertain value is `NaN`; `unavailable` maps its name to the reason.
- An array of structs is not in scope and gives an error.
- An `Uncertain` object of the RiceMath uncertain library is a handle inside a plain double. The gateway cannot recognize it, so it cannot give an error: do not pass one.
- Functions with a Complex argument are not in scope.

## Errors

The one-output public form is `r = ricemath.ellipticmodular.ellipk(m)`.
On a C status it throws `ricemath:ellipticmodular:<kind_name>` with the core
field, reason and full numeric code in its message. Kind names include
`invalid_input`, `unsupported`, `no_value`, `no_convergence`, `null_pointer`,
`panic` and `unknown_error`. A C error rejects the entire array call.

The two-output form uses the dispatcher:
`[r, err] = ricemath_ellipticmodular_call('ellipk', m)`.
On success `err = []`; on a C status `r = []` and `err` has fields
`status, kind_name, message, field, reason`. The generated namespace wrappers
accept one output only. Shape, type, unknown-name and argument-count errors
still throw in either form, with identifier `ricemath:ellipticmodular:invalid_input`.
The dispatcher returns no partial result on error and stores no last-error state.

To catch an error, use `try` and `catch`, and read `err.identifier`:

- `ricemath:ellipticmodular:invalid_input`: an input is out of range, not finite, or has a wrong class or shape.
- `ricemath:ellipticmodular:no_value`: the true value does not exist (for example `ellipk(1)`).
- `ricemath:ellipticmodular:no_convergence`: the iteration did not settle.
- `ricemath:ellipticmodular:unsupported`: the input is valid but this release does not support it (for example `abs(q)` above 0.6 in a theta function).

## Number types

- Inputs are dense real `double` arrays by default.
- A `single` input, or a `single` field, selects `single` for the whole call. Floating outputs are then `single`.
- A complex number is a struct with real array fields `re` and `im`. MATLAB complex arrays are not used.
- Reduction fields stay `int64` (`a`, `b`, `c`, `d`) and `uint8` (`eta_root`).
- Singleton sizes broadcast. A shape that does not fit throws `ricemath:ellipticmodular:invalid_input`.

**MATLAB and Octave differ in these points:**

- Octave installs a local package with `pkg install -local`. MATLAB uses the checkout paths.
- Octave builds the MEX file with `mkoctfile`. MATLAB builds it with `mex`.

## Accuracy

The library was compared with a slow, high-precision reference for each function, in `double` and in `single`. The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) lists each function that has reference rows.
The report gives, for each function, the largest error as a multiple of the machine step of the number type times the size of the answer.
For the functions on this page the largest multiple is 18140 (`jacobi_cn`, `f64`). The result of this binding has the same bits as the result of the Rust library.

## Release notes

- **Unreleased:** the MATLAB and Octave package is in this repository. It has no package registry. Build it from a checkout, as the Install section says.
- **0.1.1:** the package version is 0.1.1. The public calls work in `double` and `single`.
- **0.1.0:** the first release of the library (the functions listed above, in Rust).

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

These notes are for maintainers.

### Build with Octave

Run these commands from the checkout root. Install Rust, Python 3, Octave 8 or newer,
and the Octave development tools (`mkoctfile`) first. Python generates metadata;
it is not a runtime dependency. The gate uses these build commands on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_ellipticmodular_mex.mex
```

For use directly from the checkout:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
ricemath.ellipticmodular.ellipk(0.5)
```

To build and install a local binary package:

```matlab
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target/matlab/ricemath_ellipticmodular_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-ellipticmodular');
ricemath.ellipticmodular.ellipk(0.5)
```

`build_pkg` writes `ricemath-ellipticmodular-<version>.tar.gz` under `out_dir`,
which must be outside the checkout. Its staging directory is removed by
`onCleanup`, including on failure. It copies the dispatcher, generated namespace,
MEX binary, gateway sources under `doc/src`, DESCRIPTION and both licences. COPYING
contains the MIT licence; LICENSE-APACHE provides the alternative licence. INDEX
is written from `tools/matlab/gen_mex.py --list`. Installation needs neither Rust
nor Python. The binary is specific to the Octave ABI and host platform.
Use `pkg unload ricemath-ellipticmodular` and
`pkg uninstall -local ricemath-ellipticmodular` to remove the local installation.

### Build with MATLAB

Build the C archive as above. On Linux, run this command in MATLAB from the root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_elliptic_modular_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_ellipticmodular_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Create `target/matlab` first. Other platforms need their native C archive and
linker options. MATLAB is not run by the gate: no MATLAB licence is available.
MATLAB `checkcode` is an owner step (D54); no MATLAB validation result is claimed.
The Octave tarball is for Octave; use the checkout paths in MATLAB.

### Bits

The gateway calls the C library element by element, with the Rust result bits
in the selected precision. It performs no numerical approximation itself.
All core transcendental math uses `libm`. The gate compares every C-exported
fixture-result row in f64 and f32 with the native Rust result stream: floating
bits, status codes and detail fields. Printed decimal output is only an example,
not an accuracy bound. The fixture tolerances and [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json)
describe numerical accuracy.

### Lint and tests

Run `nice -n 10 tools/gate.sh`; success ends with `GATE GREEN`. MATLAB steps:

- `python3 -I tools/matlab/gen_mex.py --check` checks generated files against the header.
- `mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` check hand-written
  and generated MATLAB files with miss_hit.
- GCC warnings and analysis, clang-tidy and cppcheck lint the C MEX gateway.
- `mkoctfile --mex` builds the gateway; `matlab/tests/run_tests.m` discovers every
  `test_*.m` and runs its Octave `%!test` blocks. Native Rust fixture results supply
  the replay bits and codes through `RICEMATH_ELLIPTIC_MODULAR_RESULTS`.
- `test_docs.m` checks this script and output, reports a changed output line number,
  and checks every `--list` name. `test_pkg.m` builds and installs under temporary
  prefixes in a separate Octave process, loads the installed namespace, calls it,
  uninstalls it and removes the folders through `onCleanup`. The checkout is not
  a package build destination. Tests take less than one minute.

A justified exception uses `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`. Generated files are never
edited by hand. Regenerate them with the generator when the C header changes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
