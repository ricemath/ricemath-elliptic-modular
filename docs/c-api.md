# ricemath-elliptic-modular, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

The C library gives the same bits as the Rust crate for the same input and precision. The header also works in C++.

## Install

The C library is in this repository. Build it from a checkout, or use a prebuilt archive below.

- **You need:** a Rust toolchain (version 1.85 or later), `cargo`, and a C99 compiler.
- **Platforms:** Linux, macOS and Windows (x86_64 MSVC). The project tests the C smoke program on Linux (x86_64 and aarch64), macOS (Apple arm64) and Windows.
- **Build:**

```sh
cargo build --release -p ricemath-elliptic-modular-capi
```

- **Compile and link a program on Linux (static library):**

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o prog
./prog
```

- **Or link the shared library:**

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_elliptic_modular_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

- **Import line:** `#include "ricemath_elliptic.h"` (the header is `capi/include/ricemath_elliptic.h`).

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-elliptic-modular/releases).
A push of a `v<version>` or `c-v<version>` tag builds the release archives.
A manual workflow run only builds workflow artifacts.

The archive name is `ricemath-elliptic-modular-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-elliptic-modular-capi-<version>-<target>.zip`.
The archives for a fixed processor level add the level: `ricemath-elliptic-modular-capi-<version>-<target>-<level>`.
Select the archive for your system. Use the normal archive (level `baseline`) unless you know that your processor has a higher level.

| Archive | System | Target | Level |
|---|---|---|---|
| Normal, recommended | Linux, x86_64, glibc | `x86_64-unknown-linux-gnu` | baseline |
| Normal, recommended | Linux, Arm64, glibc | `aarch64-unknown-linux-gnu` | baseline |
| Normal, recommended | macOS, Intel | `x86_64-apple-darwin` | baseline |
| Normal, recommended | macOS, Apple silicon | `aarch64-apple-darwin` | baseline |
| Normal, recommended | Windows, x86_64, MSVC | `x86_64-pc-windows-msvc` | baseline |
| Normal, recommended | Windows, Arm64, MSVC | `aarch64-pc-windows-msvc` | baseline |
| Processor level | Linux, x86_64, glibc | `x86_64-unknown-linux-gnu` | `x86-64-v3` |
| Processor level | Linux, x86_64, glibc | `x86_64-unknown-linux-gnu` | `x86-64-v4` |
| Processor level | Windows, x86_64, MSVC | `x86_64-pc-windows-msvc` | `x86-64-v3` |
| Processor level | Windows, x86_64, MSVC | `x86_64-pc-windows-msvc` | `x86-64-v4` |

The level archives are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit.
Their results are replayed against the baseline results before release.
If the build machine has no processor of level `x86-64-v4`, the release text says `<target> x86-64-v4: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end of the output marks each level, for example `x86-64-v3 (supported, searched)`.
A program stops (illegal instruction) on a processor below the level of its archive.
Use the normal archive if you are not sure.

Each archive has one folder with the same name as the archive, without the extension.
The folder contains `include/ricemath_elliptic.h` and libraries in `lib/`.
Unix archives contain a shared library and a static library.
Windows archives contain a DLL and its import library (`.dll.lib`).
They also contain the static library (`.lib`) if the build produces it.
Each archive includes `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.

Download `SHA256SUMS.txt` and the ten archives from the same release.
Put the files in one folder.
Run this command in that folder with a SHA256 tool:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
If a checksum fails, download the archive again before use.
Extract the archive after the check passes.
Use its `include/` and `lib/` paths when you compile and link your program.
Put the shared library on your system library search path when you run the program.
On Linux and macOS the library names itself by its install name (`@rpath/lib<name>.dylib`) or its SONAME (`lib<name>.so`), not by the build folder, so the program finds it in the standard folders or in an rpath set at link time.
The Windows import library needs the matching DLL at run time.

## Quick start

The first program gets a result. It prints the complete elliptic integral K for `m` = 0.5.

```c
#include <stdio.h>
#include "ricemath_elliptic.h"

int main(void)
{
    double value = 0;
    int32_t code = rm_elliptic_ellipk(0.5, &value, NULL);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("K(0.5) = %.17g\n", value);
    return 0;
}
```

```text
K(0.5) = 1.8540746773013717
```

The second program shows an error. K has a pole at `m` = 1, so the call gives the code 3 (`no_value`). A non-null `detail` pointer receives the name and the reason.

```c
#include <stdio.h>
#include "ricemath_elliptic.h"

int main(void)
{
    double value = 0;
    rm_elliptic_error_detail detail;
    int32_t code = rm_elliptic_ellipk(1.0, &value, &detail);
    printf("code=%d kind=%s field=%s reason=%s\n", (int)code,
           rm_elliptic_error_kind_name(code), detail.field, detail.reason);
    return 0;
}
```

```text
code=3 kind=no_value field= reason=K(1) is infinite
```

## Functions

Each function name below links to its section. Each math function has a single precision version with the suffix `_f32`. The five status and constant helpers use the types shown in their sections.

A parameter sets the shape of an elliptic function. The convention is `m = k^2`. A complex number has a real part `re` and an imaginary part `im`. A nome is the small number `q` used in theta series. A radian measures an angle; a half turn is pi radians. A pole is a point where a function has no finite value. A lattice is a grid of points. Its periods are steps that leave an elliptic function unchanged.

For every fallible call, `panic` (code 6) means an internal panic was caught. Report it with the input. `unknown_error` (code 7) means the core returned an error unknown to this interface. Report it and use a matching header and library. These common errors apply to each math function below.

- [`ellipk`](#ellipk)
- [`ellipe`](#ellipe)
- [`nome`](#nome)
- [`parameter_from_nome`](#parameter_from_nome)
- [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn)
- [`jacobi_sn`](#jacobi_sn)
- [`jacobi_cn`](#jacobi_cn)
- [`jacobi_dn`](#jacobi_dn)
- [`jacobi_am`](#jacobi_am)
- [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex)
- [`jacobi_sn_complex`](#jacobi_sn_complex)
- [`jacobi_cn_complex`](#jacobi_cn_complex)
- [`jacobi_dn_complex`](#jacobi_dn_complex)
- [`theta1`](#theta1)
- [`theta2`](#theta2)
- [`theta3`](#theta3)
- [`theta4`](#theta4)
- [`dedekind_eta`](#dedekind_eta)
- [`eisenstein_e4`](#eisenstein_e4)
- [`eisenstein_e6`](#eisenstein_e6)
- [`modular_discriminant`](#modular_discriminant)
- [`klein_j`](#klein_j)
- [`reduce_tau`](#reduce_tau)
- [`automorphy_factor`](#automorphy_factor)
- [`theta_q_max`](#theta_q_max)
- [`reduce_max_steps`](#reduce_max_steps)
- [`error_kind`](#error_kind)
- [`error_kind_name`](#error_kind_name)
- [`version`](#version)
- [`carlson_rf`](#carlson_rf)
- [`carlson_rd`](#carlson_rd)
- [`carlson_rc`](#carlson_rc)
- [`carlson_rj`](#carlson_rj)
- [`carlson_rg`](#carlson_rg)
- [`ellipf`](#ellipf)
- [`ellipe_incomplete`](#ellipe_incomplete)
- [`ellippi`](#ellippi)
- [`ellippi_incomplete`](#ellippi_incomplete)
- [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m)
- [`jacobi_sn_any_m`](#jacobi_sn_any_m)
- [`jacobi_cn_any_m`](#jacobi_cn_any_m)
- [`jacobi_dn_any_m`](#jacobi_dn_any_m)
- [`jacobi_arcsn`](#jacobi_arcsn)
- [`jacobi_arccn`](#jacobi_arccn)
- [`jacobi_arcdn`](#jacobi_arcdn)
- [`jacobi_epsilon`](#jacobi_epsilon)
- [`jacobi_zeta`](#jacobi_zeta)
- [`eisenstein_e2`](#eisenstein_e2)
- [`weierstrass_g2`](#weierstrass_g2)
- [`weierstrass_g3`](#weierstrass_g3)
- [`weierstrass_p`](#weierstrass_p)
- [`weierstrass_p_prime`](#weierstrass_p_prime)
- [`weierstrass_zeta`](#weierstrass_zeta)
- [`weierstrass_sigma`](#weierstrass_sigma)
- [`theta1_prime`](#theta1_prime)
- [`theta2_prime`](#theta2_prime)
- [`theta3_prime`](#theta3_prime)
- [`theta4_prime`](#theta4_prime)
- [`theta_tau`](#theta_tau)
- [`curve_discriminant`](#curve_discriminant)
- [`curve_j_invariant`](#curve_j_invariant)
- [`curve_j_invariant_fraction`](#curve_j_invariant_fraction)
- [`curve_is_on_curve`](#curve_is_on_curve)
- [`curve_neg`](#curve_neg)
- [`curve_add`](#curve_add)
- [`curve_double`](#curve_double)
- [`curve_scalar_mul`](#curve_scalar_mul)
- [`curve_point_count`](#curve_point_count)
- [`curve_point_count_legendre`](#curve_point_count_legendre)
- [`curve_point_count_bsgs`](#curve_point_count_bsgs)
- [`curve_point_count_work_len`](#curve_point_count_work_len)
- [`curve_is_prime`](#curve_is_prime)
- [`frobenius_trace`](#frobenius_trace)
- [`sato_tate_angle`](#sato_tate_angle)
- [`euler_factor`](#euler_factor)
- [`l_coefficients`](#l_coefficients)
- [`l_series`](#l_series)
- [`l_value_at_1`](#l_value_at_1)

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `int32_t rm_elliptic_ellipk(double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellipk_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | finite and at most 1. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The value is above 0; it is pi/2 at `m` = 0. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `no_value` (code 3): `m` is 1, or the computed value is not finite. Use an `m` below 1 or a less extreme input.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_ellipk(0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.8540746773013717
```

- **Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

- **Call:** `int32_t rm_elliptic_ellipe(double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellipe_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | finite and at most 1. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. It is pi/2 at `m` = 0 and 1 at `m` = 1. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `no_value` (code 3): the result is too large for the number type. Use `double` or less extreme inputs.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_ellipe(0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.3506438810476753
```

- **Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

- **Call:** `int32_t rm_elliptic_nome(double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_nome_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_nome(0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.043213918263772251
```

- **Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `parameter_from_nome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

- **Call:** `int32_t rm_elliptic_parameter_from_nome(double q, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_parameter_from_nome_f32(float q, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` (by value) | none | The nome. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `q`): `q` is not from 0 to 1. Give `q` from 0 to 1.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_parameter_from_nome(0.1, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.8024032982175765
```

- **Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `jacobi_sn_cn_dn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

- **Call:** `int32_t rm_elliptic_jacobi_sn_cn_dn(double u, double m, rm_elliptic_sn_cn_dn *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_cn_dn_f32(float u, float m, rm_elliptic_sn_cn_dn_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `rm_elliptic_sn_cn_dn *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_sn_cn_dn` with the fields `sn`, `cn` and `dn`, all `double`, no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_sn_cn_dn out;
int32_t code = rm_elliptic_jacobi_sn_cn_dn(0.3, 0.5, &out, NULL);
printf("%d %.17g %.17g %.17g\n", (int)code, out.sn, out.cn, out.dn);
```

```text
0 0.2934127331684554 0.95598586182778711 0.97824050417436126
```

- **Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `jacobi_sn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

- **Call:** `int32_t rm_elliptic_jacobi_sn(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_jacobi_sn(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.2934127331684554
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_cn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

- **Call:** `int32_t rm_elliptic_jacobi_cn(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_cn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_jacobi_cn(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.95598586182778711
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_dn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

- **Call:** `int32_t rm_elliptic_jacobi_dn(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_dn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_jacobi_dn(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.97824050417436126
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_am`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

- **Call:** `int32_t rm_elliptic_jacobi_am(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_am_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `double *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, radians. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
double out;
int32_t code = rm_elliptic_jacobi_am(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.29779474912983028
```

- **Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `jacobi_sn_cn_dn_complex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

- **Call:** `int32_t rm_elliptic_jacobi_sn_cn_dn_complex(rm_elliptic_complex z, double m, rm_elliptic_sn_cn_dn_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_cn_dn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_sn_cn_dn_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `rm_elliptic_sn_cn_dn_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_sn_cn_dn_complex` with the fields `sn`, `cn` and `dn`; each is a `rm_elliptic_complex`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_sn_cn_dn_complex out;
int32_t code = rm_elliptic_jacobi_sn_cn_dn_complex((rm_elliptic_complex){0.3, 0.2}, 0.5, &out, NULL);
printf("%d %.17g %.17g | %.17g %.17g | %.17g %.17g\n", (int)code, out.sn.re, out.sn.im, out.cn.re, out.cn.im, out.dn.re, out.dn.im);
```

```text
0 0.3018489095074437 0.18859667678838143 | 0.9735886811047143 -0.05847202451111682 | 0.98643833678223014 -0.028855174775039346
```

- **Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `jacobi_sn_complex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

- **Call:** `int32_t rm_elliptic_jacobi_sn_complex(rm_elliptic_complex z, double m, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_jacobi_sn_complex((rm_elliptic_complex){0.3, 0.2}, 0.5, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.3018489095074437 0.18859667678838143
```

- **Method:** It takes sn from the joined complex values.

### `jacobi_cn_complex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

- **Call:** `int32_t rm_elliptic_jacobi_cn_complex(rm_elliptic_complex z, double m, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_cn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_jacobi_cn_complex((rm_elliptic_complex){0.3, 0.2}, 0.5, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.9735886811047143 -0.05847202451111682
```

- **Method:** It takes cn from the joined complex values.

### `jacobi_dn_complex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

- **Call:** `int32_t rm_elliptic_jacobi_dn_complex(rm_elliptic_complex z, double m, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_dn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_jacobi_dn_complex((rm_elliptic_complex){0.3, 0.2}, 0.5, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.98643833678223014 -0.028855174775039346
```

- **Method:** It takes dn from the joined complex values.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

- **Call:** `int32_t rm_elliptic_theta1(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta1_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 514, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_theta1((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.10936903769672325 0.10882159099336351
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

- **Call:** `int32_t rm_elliptic_theta2(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta2_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 514, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_theta2((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 1.1358966622251963 -0.012259218269932171
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

- **Call:** `int32_t rm_elliptic_theta3(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta3_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 514, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_theta3((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 1.2001458155453337 -0.0080318493948845285
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

- **Call:** `int32_t rm_elliptic_theta4(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta4_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 514, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_theta4((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.80025247789202458 0.0079678675989588547
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

A modular step shifts tau by a whole number or replaces it with -1/tau. The fundamental domain is the standard region reached by these steps. A root of unity is a complex number whose whole-number power is 1.

### `dedekind_eta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `int32_t rm_elliptic_dedekind_eta(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_dedekind_eta_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_dedekind_eta((rm_elliptic_complex){0.3, 0.9}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.78871144886444811 0.059440239793931308
```

- **Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `eisenstein_e4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

- **Call:** `int32_t rm_elliptic_eisenstein_e4(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_eisenstein_e4_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_eisenstein_e4((rm_elliptic_complex){0.3, 0.9}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.71921515118137735 0.78326414955746948
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `eisenstein_e6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

- **Call:** `int32_t rm_elliptic_eisenstein_e6(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_eisenstein_e6_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_eisenstein_e6((rm_elliptic_complex){0.3, 0.9}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 1.7057554242596487 -1.5550634375639523
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `modular_discriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

- **Call:** `int32_t rm_elliptic_modular_discriminant(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_modular_discriminant_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_modular_discriminant((rm_elliptic_complex){0.3, 0.9}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 -0.00083511105968927081 0.0034954046608244634
```

- **Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `klein_j`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

- **Call:** `int32_t rm_elliptic_klein_j(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_klein_j_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_complex *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The value is 1728 at tau = i. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex out;
int32_t code = rm_elliptic_klein_j((rm_elliptic_complex){0, 1}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 1728.0000000000036 0
```

- **Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `reduce_tau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

- **Call:** `int32_t rm_elliptic_reduce_tau(rm_elliptic_complex tau, rm_elliptic_reduced *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_reduce_tau_f32(rm_elliptic_complex_f32 tau, rm_elliptic_reduced_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the input domains are the same; `float` has less range and precision).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | `rm_elliptic_reduced *` | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_reduced` with these fields: `tau` (`rm_elliptic_complex`, the reduced point); `a`, `b`, `c`, `d` (`int64_t`, the whole numbers of the matrix); `eta_root` (`uint8_t`, from 0 to 23, the eta root is exp(i*pi*eta_root/12)). The reduced point is (a*tau+b)/(c*tau+d), with the input tau. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 517): `out` is null. Give a valid pointer.
- **Example:** the first number is the status code.

```c
rm_elliptic_reduced out;
int32_t code = rm_elliptic_reduce_tau((rm_elliptic_complex){0.3, 0.05}, &out, NULL);
printf("%d %.17g %.17g %lld %lld %lld %lld %u\n", (int)code, out.tau.re, out.tau.im, (long long)out.a, (long long)out.b, (long long)out.c, (long long)out.d, (unsigned)out.eta_root);
```

```text
0 -0.30769230769230765 1.5384615384615379 -4 1 3 -1 20
```

- **Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `automorphy_factor`

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

- **Call:** `int32_t rm_elliptic_automorphy_factor(const rm_elliptic_reduced *r, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_automorphy_factor_f32(const rm_elliptic_reduced_f32 *r, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `const rm_elliptic_reduced *` | none | The result of `rm_elliptic_reduce_tau` for `tau`. The function only reads it. | Must not be null. |
| `tau` | `rm_elliptic_complex` (by value) | none | The original point that you gave to `rm_elliptic_reduce_tau`. | Both parts finite. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex`, no unit: c*tau+d at the original `tau`. On an error, `*out` does not change.
- **Errors:** `null_pointer` (code 261 for `r`, code 773 for `out`) when `r` or `out` is null. Give valid pointers. The calculation itself gives no other error.
- **Example:** the first number is the status code.

```c
rm_elliptic_complex tau = {0.3, 0.05};
rm_elliptic_reduced reduced;
rm_elliptic_complex out;
int32_t code = rm_elliptic_reduce_tau(tau, &reduced, NULL);
if (code == 0) { code = rm_elliptic_automorphy_factor(&reduced, tau, &out, NULL); }
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 -0.10000000000000003 0.15000000000000002
```

- **Method:** It computes `c * tau + d` with one rounding in the real part.

A Carlson symmetric integral uses arguments that can be exchanged in the defining integral. Duplication repeatedly brings the arguments closer before a short series is used. A Cauchy principal value is the limit found by removing equal small intervals on each side of a pole.

### `carlson_rf`

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

- **Call:** `int32_t rm_elliptic_carlson_rf(double x, double y, double z, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_carlson_rf_f32(float x, float y, float z, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite and at least 0; at most one of x, y and z may be 0. |
| `y` | `double` | none | The second Carlson argument. | Finite and at least 0. |
| `z` | `double` | none | The point. | Finite and at least 0. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 1029): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_carlson_rf(0.5, 1.0, 1.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.0280568010521267
```

- **Method:** It uses Carlson duplication and a series near equal arguments.

### `carlson_rd`

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

- **Call:** `int32_t rm_elliptic_carlson_rd(double x, double y, double z, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_carlson_rd_f32(float x, float y, float z, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite and at least 0. |
| `y` | `double` | none | The second Carlson argument. | Finite and at least 0. |
| `z` | `double` | none | The point. | Finite and above 0; x and y cannot both be 0. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 1029): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_carlson_rd(0.5, 1.0, 1.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.82154573752379856
```

- **Method:** It uses Carlson duplication and a series near equal arguments.

### `carlson_rc`

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

- **Call:** `int32_t rm_elliptic_carlson_rc(double x, double y, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_carlson_rc_f32(float x, float y, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite and at least 0. |
| `y` | `double` | none | The second Carlson argument. | Finite and not 0; negative y selects the Cauchy principal value. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_carlson_rc(0.5, 1.0, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.1107207345395915
```

- **Method:** It uses Carlson duplication and a series near equal arguments.

### `carlson_rj`

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

- **Call:** `int32_t rm_elliptic_carlson_rj(double x, double y, double z, double p, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_carlson_rj_f32(float x, float y, float z, float p, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite and at least 0; at most one of x, y and z may be 0. |
| `y` | `double` | none | The second Carlson argument. | Finite and at least 0. |
| `z` | `double` | none | The point. | Finite and at least 0. |
| `p` | `double` | none | The fourth Carlson argument. | Finite and above 0. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 1285): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_carlson_rj(0.5, 1.0, 1.5, 2.0, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.67839287115050706
```

- **Method:** It uses Carlson duplication and a series near equal arguments.

### `carlson_rg`

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

- **Call:** `int32_t rm_elliptic_carlson_rg(double x, double y, double z, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_carlson_rg_f32(float x, float y, float z, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite and at least 0. |
| `y` | `double` | none | The second Carlson argument. | Finite and at least 0. |
| `z` | `double` | none | The point. | Finite and at least 0. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 1029): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_carlson_rg(0.5, 1.0, 1.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.99125559059025814
```

- **Method:** It combines RF and RD, with separate formulas at zero arguments.

### `ellipf`

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

- **Call:** `int32_t rm_elliptic_ellipf(double phi, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellipf_f32(float phi, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `double` | radians | The angle of integration. | Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite and at most 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_ellipf(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.30225466857501759
```

- **Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### `ellipe_incomplete`

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

- **Call:** `int32_t rm_elliptic_ellipe_incomplete(double phi, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellipe_incomplete_f32(float phi, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `double` | radians | The angle of integration. | Finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite and at most 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_ellipe_incomplete(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.29777537195316017
```

- **Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### `ellippi`

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

- **Call:** `int32_t rm_elliptic_ellippi(double n, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellippi_f32(float n, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` | none | The characteristic of the third-kind integral. | Finite and below 1. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite and below 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_ellippi(0.2, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 2.0929565827318752
```

- **Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### `ellippi_incomplete`

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

- **Call:** `int32_t rm_elliptic_ellippi_incomplete(double n, double phi, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellippi_incomplete_f32(float n, float phi, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` | none | The characteristic of the third-kind integral. | Finite and below 1. |
| `phi` | `double` | radians | The angle of integration. | Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite and at most 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The value of the integral. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 1029): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_ellippi_incomplete(0.2, 0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.30406555069013841
```

- **Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### `jacobi_sn_cn_dn_any_m`

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

- **Call:** `int32_t rm_elliptic_jacobi_sn_cn_dn_any_m(double u, double m, rm_elliptic_sn_cn_dn *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_cn_dn_any_m_f32(float u, float m, rm_elliptic_sn_cn_dn_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite; its scaled value must also be finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Any finite number. |
| `out` | `rm_elliptic_sn_cn_dn *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_sn_cn_dn`, no unit. Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_sn_cn_dn out = {0};
int32_t code = rm_elliptic_jacobi_sn_cn_dn_any_m(0.3, -0.5, &out, NULL);
printf("%d %.17g %.17g %.17g\n", (int)code, out.sn, out.cn, out.dn);
```

```text
0 0.29763502103862616 0.95467973386436589 1.0219066996914794
```

- **Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### `jacobi_sn_any_m`

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

- **Call:** `int32_t rm_elliptic_jacobi_sn_any_m(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_sn_any_m_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite; its scaled value must also be finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Any finite number. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The real Jacobi sn value. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_sn_any_m(0.3, -0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.29763502103862616
```

- **Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### `jacobi_cn_any_m`

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

- **Call:** `int32_t rm_elliptic_jacobi_cn_any_m(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_cn_any_m_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite; its scaled value must also be finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Any finite number. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The real Jacobi cn value. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_cn_any_m(0.3, -0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.95467973386436589
```

- **Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### `jacobi_dn_any_m`

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

- **Call:** `int32_t rm_elliptic_jacobi_dn_any_m(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_dn_any_m_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite; its scaled value must also be finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Any finite number. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The real Jacobi dn value. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_dn_any_m(0.3, -0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.0219066996914794
```

- **Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### `jacobi_arcsn`

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

- **Call:** `int32_t rm_elliptic_jacobi_arcsn(double x, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_arcsn_f32(float x, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite, from -1 to 1. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite, from 0 to 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_arcsn(0.5, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.53562273280540329
```

- **Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### `jacobi_arccn`

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

- **Call:** `int32_t rm_elliptic_jacobi_arccn(double x, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_arccn_f32(float x, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite, from -1 to 1. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite, from 0 to 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_arccn(0.5, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 1.1424290580457772
```

- **Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### `jacobi_arcdn`

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

- **Call:** `int32_t rm_elliptic_jacobi_arcdn(double x, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_arcdn_f32(float x, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` | none | The first argument or inverse value. | Finite, from sqrt(1 - m) to 1. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite, above 0 and at most 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_arcdn(0.9, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.68879279239550883
```

- **Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### `jacobi_epsilon`

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

- **Call:** `int32_t rm_elliptic_jacobi_epsilon(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_epsilon_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite, from 0 to 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The real Jacobi epsilon value. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_epsilon(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.29561845563432537
```

- **Method:** It evaluates E(am(u | m) | m).

### `jacobi_zeta`

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

- **Call:** `int32_t rm_elliptic_jacobi_zeta(double u, double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_jacobi_zeta_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` | none | The real Jacobi argument. | Finite. |
| `m` | `double` | none | The elliptic parameter m = k^2. | Finite, from 0 to 1. |
| `out` | `double *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `double`, no unit. The real Jacobi zeta value. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
double out = {0};
int32_t code = rm_elliptic_jacobi_zeta(0.3, 0.5, &out, NULL);
printf("%d %.17g\n", (int)code, out);
```

```text
0 0.077076468477655841
```

- **Method:** It evaluates E(am(u | m) | m) and subtracts u E(m)/K(m), with a zero ratio at m = 1.

An Eisenstein series is a sum associated with a lattice. E2 is quasimodular: it needs an extra correction under a modular step. The Weierstrass functions below use lattice periods 1 and tau. A derivative measures the rate of change with the argument. A quasi-periodic function has a known change when the argument moves by a period.

### `eisenstein_e2`

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

- **Call:** `int32_t rm_elliptic_eisenstein_e2(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_eisenstein_e2_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 517): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_eisenstein_e2((rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.98967405352314453 -0.0075170332429234802
```

- **Method:** It reduces tau and sums the E2 series with its modular correction.

### `weierstrass_g2`

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

- **Call:** `int32_t rm_elliptic_weierstrass_g2(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_g2_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 517): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_g2((rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 143.3062932218582 9.813384480914312
```

- **Method:** It scales the Eisenstein series E4.

### `weierstrass_g3`

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

- **Call:** `int32_t rm_elliptic_weierstrass_g3(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_g3_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 517): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_g3((rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 222.71211933374249 -46.128765035741822
```

- **Method:** It scales the Eisenstein series E6.

### `weierstrass_p`

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

- **Call:** `int32_t rm_elliptic_weierstrass_p(rm_elliptic_complex z, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_p_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite; avoid lattice points a + b*tau for integers a and b. |
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_p((rm_elliptic_complex){0.2, 0.1}, (rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 12.191532706694884 -15.677998433690018
```

- **Method:** It reduces the lattice and uses theta values.

### `weierstrass_p_prime`

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

- **Call:** `int32_t rm_elliptic_weierstrass_p_prime(rm_elliptic_complex z, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_p_prime_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite; avoid lattice points a + b*tau for integers a and b. |
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_p_prime((rm_elliptic_complex){0.2, 0.1}, (rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 -29.144182983693135 178.00248687650608
```

- **Method:** It reduces the lattice and uses theta values.

### `weierstrass_zeta`

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

- **Call:** `int32_t rm_elliptic_weierstrass_zeta(rm_elliptic_complex z, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_zeta_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite; avoid lattice points a + b*tau for integers a and b. |
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_zeta((rm_elliptic_complex){0.2, 0.1}, (rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 3.9975598051331893 -2.0273589405046208
```

- **Method:** It reduces the lattice and uses theta values and a theta derivative.

### `weierstrass_sigma`

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

- **Call:** `int32_t rm_elliptic_weierstrass_sigma(rm_elliptic_complex z, rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_weierstrass_sigma_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite; lattice points give zero. |
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (kind 2, at `tau`): a reduction matrix entry cannot stay exact. Use a less extreme `tau` or `double`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_weierstrass_sigma((rm_elliptic_complex){0.2, 0.1}, (rm_elliptic_complex){0.1, 1.2}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.20025126596874215 0.09977013066702746
```

- **Method:** It reduces the lattice and uses theta values and a theta derivative.

### `theta1_prime`

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

- **Call:** `int32_t rm_elliptic_theta1_prime(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta1_prime_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite. |
| `q` | `rm_elliptic_complex` | none | The nome exp(i*pi*tau). | Both parts finite; size at most 0.6. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts of the derivative, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (code 514, at `q`): its size is above 0.6 but below 1. Use a smaller nome or `theta_tau`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_theta1_prime((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 1.0909745397689754 -0.00821184902066034
```

- **Method:** It differentiates the theta series and restores the factors from argument reduction.

### `theta2_prime`

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

- **Call:** `int32_t rm_elliptic_theta2_prime(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta2_prime_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite. |
| `q` | `rm_elliptic_complex` | none | The nome exp(i*pi*tau). | Both parts finite; size at most 0.6. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts of the derivative, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (code 514, at `q`): its size is above 0.6 but below 1. Use a smaller nome or `theta_tau`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_theta2_prime((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 -0.12326888778383405 -0.12191132602141656
```

- **Method:** It differentiates the theta series and restores the factors from argument reduction.

### `theta3_prime`

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

- **Call:** `int32_t rm_elliptic_theta3_prime(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta3_prime_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite. |
| `q` | `rm_elliptic_complex` | none | The nome exp(i*pi*tau). | Both parts finite; size at most 0.6. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts of the derivative, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (code 514, at `q`): its size is above 0.6 but below 1. Use a smaller nome or `theta_tau`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_theta3_prime((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 -0.081399191443187746 -0.079231743464504151
```

- **Method:** It differentiates the theta series and restores the factors from argument reduction.

### `theta4_prime`

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

- **Call:** `int32_t rm_elliptic_theta4_prime(rm_elliptic_complex z, rm_elliptic_complex q, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta4_prime_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite. |
| `q` | `rm_elliptic_complex` | none | The nome exp(i*pi*tau). | Both parts finite; size at most 0.6. |
| `out` | `rm_elliptic_complex *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_complex`, no unit. Fields `re` and `im` are the real and imaginary parts of the derivative, each a `double`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (code 514, at `q`): its size is above 0.6 but below 1. Use a smaller nome or `theta_tau`.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_complex out = {0};
int32_t code = rm_elliptic_theta4_prime((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0}, &out, NULL);
printf("%d %.17g %.17g\n", (int)code, out.re, out.im);
```

```text
0 0.080725608385653458 0.078626418751713473
```

- **Method:** It differentiates the theta series and restores the factors from argument reduction.

### `theta_tau`

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

- **Call:** `int32_t rm_elliptic_theta_tau(rm_elliptic_complex z, rm_elliptic_complex tau, rm_elliptic_theta *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_theta_tau_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 tau, rm_elliptic_theta_f32 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** You own all pointer storage. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` | none | The point. | Both parts finite. |
| `tau` | `rm_elliptic_complex` | none | The period ratio; a lattice has periods 1 and tau. | Both parts finite; imaginary part above 0. |
| `out` | `rm_elliptic_theta *` | none | Receives the result. | Valid, aligned, writable and not null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives error details. | May be null; otherwise valid, aligned and writable. |

- **Result:** `rm_elliptic_theta`, no unit. Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with `double re` and `double im`. Status 0 writes `*out`; errors leave it unchanged.
- **Errors:**
  - `invalid_input` (kind 1, at the named argument): an input violates the table limits. Correct that argument.
  - `unsupported` (code 514, at `tau`): reduction exceeded 64 steps. Use a less extreme tau.
  - `no_convergence` (code 4): an iteration reached its limit. Try less extreme inputs.
  - `no_value` (code 3): the result is infinite or too large for the number type. Move away from a pole or use `double`.
  - `null_pointer` (code 773): `out` is null. Supply storage for the result.
- **Example:** The first number is the status code.

```c
rm_elliptic_theta out = {0};
int32_t code = rm_elliptic_theta_tau((rm_elliptic_complex){0.1, 0.1}, (rm_elliptic_complex){0.1, 0.02}, &out, NULL);
printf("%d %.17g %.17g %.17g %.17g %.17g %.17g %.17g %.17g\n", (int)code, out.theta1.re, out.theta1.im, out.theta2.re, out.theta2.im, out.theta3.re, out.theta3.im, out.theta4.re, out.theta4.im);
```

```text
0 0.56852620552479372 1.7424423083391947 2.5674327318295371 2.0956066590833937 2.6329197051067901 2.06226014753102 0.0088470464901635459 -1.3808729276163998
```

- **Method:** It transforms tau and sums the theta series with the continuous root exp(i*pi*tau/4).

### `theta_q_max`

**In plain words:** Gives the largest nome size accepted by the theta functions that take `q`.

- **Call:** `double rm_elliptic_theta_q_max(void);`
- **Inputs:** None. This function takes no pointer.

- **Result:** `double`. The limit on |q|, with no unit. The limit is 0.6.
- **Errors:** None. This function does not return a status or take `detail`.
- **Example:**

```c
printf("%.17g\n", rm_elliptic_theta_q_max());
```

```text
0.59999999999999998
```

- **Method:** It returns the fixed theta nome limit.

### `reduce_max_steps`

**In plain words:** Gives the largest number of steps allowed in a modular reduction.

- **Call:** `size_t rm_elliptic_reduce_max_steps(void);`
- **Inputs:** None. This function takes no pointer.

- **Result:** `size_t`. The step count, with no unit. The limit is 1000.
- **Errors:** None. This function does not return a status or take `detail`.
- **Example:**

```c
printf("%zu\n", rm_elliptic_reduce_max_steps());
```

```text
1000
```

- **Method:** It returns the fixed reduction step limit.

### `error_kind`

**In plain words:** Gets the kind of an error from a full C status code. Use it before you compare the status with an error constant.

- **Call:** `int32_t rm_elliptic_error_kind(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | The full status from a C call. | Any int32_t value. |

- **Result:** `int32_t`. The kind from 0 to 255, with no unit. The argument position is removed.
- **Errors:** None. This function does not return a status or take `detail`.
- **Example:**

```c
printf("%d\n", (int)rm_elliptic_error_kind(514));
```

```text
2
```

- **Method:** It keeps the low eight bits of the code.

### `error_kind_name`

**In plain words:** Gets the text name of an error kind from a full C status code. Use it in an error message.

- **Call:** `const char *rm_elliptic_error_kind_name(int32_t code);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | The full status from a C call. | Any int32_t value. |

- **Result:** `const char *`. A pointer to a static, null-terminated name, with no unit. The names are in the Errors table. An unrecognized kind gives `unknown`. Do not change or free the text.
- **Errors:** None. This function does not return a status or take `detail`.
- **Example:**

```c
printf("%s %s\n", rm_elliptic_error_kind_name(514), rm_elliptic_error_kind_name(255));
```

```text
unsupported unknown
```

- **Method:** It looks up the name for the low eight bits of the code.

### `version`

**In plain words:** Gives the version of the C library. Use it when you report a problem.

- **Call:** `const char *rm_elliptic_version(void);`
- **Inputs:** None. This function takes no pointer.

- **Result:** `const char *`. A pointer to a static, null-terminated version string, with no unit. Do not change or free the text.
- **Errors:** None. This function does not return a status or take `detail`.
- **Example:**

```c
printf("%s\n", rm_elliptic_version());
```

```text
0.1.2
```

- **Method:** It returns the version recorded when the library was built.

### `curve_discriminant`

**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b as an exact whole number. A curve is smooth when this number is not 0.
- **Call:** `int32_t rm_elliptic_curve_discriminant(int64_t a, int64_t b, rm_elliptic_i128 *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_i128 d;
int32_t code = rm_elliptic_curve_discriminant(2, 3, &d, NULL);
printf("%d %lld %llu\n", (int)code, (long long)d.hi, (unsigned long long)d.lo);
```
```text
0 -1 18446744073709547216
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_j_invariant`

**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a double. Two curves over the complex numbers are the same shape when their j-invariants are equal.
- **Call:** `int32_t rm_elliptic_curve_j_invariant(int64_t a, int64_t b, double *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
double j;
int32_t code = rm_elliptic_curve_j_invariant(-1, 0, &j, NULL);
printf("%d %.17g\n", (int)code, j);
```
```text
0 1728
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_j_invariant_fraction`

**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two exact whole numbers. The denominator is above 0.
- **Call:** `int32_t rm_elliptic_curve_j_invariant_fraction(int64_t a, int64_t b, rm_elliptic_fraction *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_fraction f;
int32_t code = rm_elliptic_curve_j_invariant_fraction(-1, 0, &f, NULL);
printf("%d %llu %llu\n", (int)code, (unsigned long long)f.num.lo, (unsigned long long)f.den.lo);
```
```text
0 1728 1
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_is_on_curve`

**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements. The answer is 1 for yes and 0 for no.
- **Call:** `int32_t rm_elliptic_curve_is_on_curve(int64_t a, int64_t b, uint64_t p, rm_elliptic_point pt, int32_t *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `pt` | `rm_elliptic_point` | none | The point. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_point pt = {0, 3, 6};
int32_t on;
int32_t code = rm_elliptic_curve_is_on_curve(2, 3, 97, pt, &on, NULL);
printf("%d %d\n", (int)code, (int)on);
```
```text
0 1
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_neg`

**In plain words:** Gives the negative of a point of the curve over the field with p elements. The negative has the same x and the opposite y.
- **Call:** `int32_t rm_elliptic_curve_neg(int64_t a, int64_t b, uint64_t p, rm_elliptic_point pt, rm_elliptic_point *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `pt` | `rm_elliptic_point` | none | The point. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_point pt = {0, 3, 6};
rm_elliptic_point r;
int32_t code = rm_elliptic_curve_neg(2, 3, 97, pt, &r, NULL);
printf("%d %d %llu %llu\n", (int)code, (int)r.infinity, (unsigned long long)r.x, (unsigned long long)r.y);
```
```text
0 0 3 91
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_add`

**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.
- **Call:** `int32_t rm_elliptic_curve_add(int64_t a, int64_t b, uint64_t p, rm_elliptic_point p1, rm_elliptic_point p2, rm_elliptic_point *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `p1` | `rm_elliptic_point` | none | The first point. | See the Rust limits. |
| `p2` | `rm_elliptic_point` | none | The second point. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_point pt = {0, 3, 6};
rm_elliptic_point r;
int32_t code = rm_elliptic_curve_add(2, 3, 97, pt, pt, &r, NULL);
printf("%d %d %llu %llu\n", (int)code, (int)r.infinity, (unsigned long long)r.x, (unsigned long long)r.y);
```
```text
0 0 80 10
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_double`

**In plain words:** Gives twice a point of the curve over the field with p elements.
- **Call:** `int32_t rm_elliptic_curve_double(int64_t a, int64_t b, uint64_t p, rm_elliptic_point pt, rm_elliptic_point *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `pt` | `rm_elliptic_point` | none | The point. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_point pt = {0, 3, 6};
rm_elliptic_point r;
int32_t code = rm_elliptic_curve_double(2, 3, 97, pt, &r, NULL);
printf("%d %d %llu %llu\n", (int)code, (int)r.infinity, (unsigned long long)r.x, (unsigned long long)r.y);
```
```text
0 0 80 10
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_scalar_mul`

**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.
- **Call:** `int32_t rm_elliptic_curve_scalar_mul(int64_t a, int64_t b, uint64_t p, rm_elliptic_point pt, uint64_t k, rm_elliptic_point *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `pt` | `rm_elliptic_point` | none | The point. | See the Rust limits. |
| `k` | `uint64_t` | none | The multiplier. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
rm_elliptic_point pt = {0, 3, 6};
rm_elliptic_point r;
int32_t code = rm_elliptic_curve_scalar_mul(2, 3, 97, pt, 5, &r, NULL);
printf("%d %d %llu %llu\n", (int)code, (int)r.infinity, (unsigned long long)r.x, (unsigned long long)r.y);
```
```text
0 1 0 0
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_point_count`

**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.
- **Call:** `int32_t rm_elliptic_curve_point_count(int64_t a, int64_t b, uint64_t p, uint64_t *work, size_t work_len, uint64_t *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `work` | `uint64_t *` | none | Work memory of the caller. | Must not be null. |
| `work_len` | `size_t` | none | Number of values in work. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
uint64_t work[64];
uint64_t n;
int32_t code = rm_elliptic_curve_point_count(2, 3, 97, work, 64, &n, NULL);
printf("%d %llu\n", (int)code, (unsigned long long)n);
```
```text
0 100
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_point_count_legendre`

**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.
- **Call:** `int32_t rm_elliptic_curve_point_count_legendre(int64_t a, int64_t b, uint64_t p, uint64_t *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
uint64_t n;
int32_t code = rm_elliptic_curve_point_count_legendre(2, 3, 97, &n, NULL);
printf("%d %llu\n", (int)code, (unsigned long long)n);
```
```text
0 100
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_point_count_bsgs`

**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.
- **Call:** `int32_t rm_elliptic_curve_point_count_bsgs(int64_t a, int64_t b, uint64_t p, uint64_t *work, size_t work_len, uint64_t *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `int64_t` | none | The coefficient a. | See the Rust limits. |
| `b` | `int64_t` | none | The coefficient b. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `work` | `uint64_t *` | none | Work memory of the caller. | Must not be null. |
| `work_len` | `size_t` | none | Number of values in work. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
uint64_t work[1024];
uint64_t n;
int32_t code = rm_elliptic_curve_point_count_bsgs(2, 3, 10007, work, 1024, &n, NULL);
printf("%d %llu\n", (int)code, (unsigned long long)n);
```
```text
0 9846
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_point_count_work_len`

**In plain words:** Gives the number of 64-bit values of work memory that the point count needs for the prime p. You give that memory to the count.
- **Call:** `size_t rm_elliptic_curve_point_count_work_len(uint64_t p);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
size_t n = rm_elliptic_curve_point_count_work_len(10007);
printf("%d\n", n > 0 ? 1 : 0);
```
```text
1
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `curve_is_prime`

**In plain words:** Tells if a whole number is prime. The answer is 1 for yes and 0 for no.
- **Call:** `int32_t rm_elliptic_curve_is_prime(uint64_t n);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64_t` | none | The count of values (or the number to test). | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
printf("%d %d\n", (int)rm_elliptic_curve_is_prime(97), (int)rm_elliptic_curve_is_prime(91));
```
```text
1 0
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `frobenius_trace`

**In plain words:** Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.
- **Call:** `int32_t rm_elliptic_frobenius_trace(uint64_t p, uint64_t count, int64_t *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `count` | `uint64_t` | none | The number of points. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
int64_t t;
int32_t code = rm_elliptic_frobenius_trace(97, 90, &t, NULL);
printf("%d %lld\n", (int)code, (long long)t);
```
```text
0 8
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `sato_tate_angle`

**In plain words:** Gives the angle whose cosine is a_p / (2 sqrt(p)), in radians. Over many primes these angles follow the Sato-Tate law.
- **Call:** `int32_t rm_elliptic_sato_tate_angle(int64_t a_p, uint64_t p, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_sato_tate_angle_f32(int64_t a_p, uint64_t p, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_p` | `int64_t` | none | The trace a_p. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
double a;
int32_t code = rm_elliptic_sato_tate_angle(3, 97, &a, NULL);
printf("%d %.17g\n", (int)code, a);
```
```text
0 1.4178993737649896
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `euler_factor`

**In plain words:** Gives the local factor of the L-series at the prime p and the real number s. Give good = 1 for a prime of good reduction and 0 for a bad prime.
- **Call:** `int32_t rm_elliptic_euler_factor(int64_t a_p, uint64_t p, int32_t good, double s, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_euler_factor_f32(int64_t a_p, uint64_t p, int32_t good, float s, float *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a_p` | `int64_t` | none | The trace a_p. | See the Rust limits. |
| `p` | `uint64_t` | none | The prime p. | See the Rust limits. |
| `good` | `int32_t` | none | 1 for good reduction, else 0. | See the Rust limits. |
| `s` | `double` | none | The real number s. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
double e;
int32_t code = rm_elliptic_euler_factor(3, 97, 1, 2.0, &e, NULL);
printf("%d %.17g\n", (int)code, e);
```
```text
0 1.0003178489735121
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `l_coefficients`

**In plain words:** Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i + 1.
- **Call:** `int32_t rm_elliptic_l_coefficients(const int64_t *ap, const uint8_t *bad, size_t n, int64_t *out, size_t out_len, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ap` | `const int64_t *` | none | The traces; index i is the number i + 1. | Must not be null. |
| `bad` | `const uint8_t *` | none | 0 or 1 for each index. | Must not be null. |
| `n` | `size_t` | none | The count of values (or the number to test). | See the Rust limits. |
| `out_len` | `size_t` | none | Number of values in out. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
int64_t ap[6] = {-2, -1, 1, -2, 1, 4};
uint8_t bad[6] = {1, 0, 0, 0, 0, 0};
int64_t out[6];
int32_t code = rm_elliptic_l_coefficients(ap, bad, 6, out, 6, NULL);
printf("%d %lld %lld %lld\n", (int)code, (long long)out[0], (long long)out[1], (long long)out[3]);
```
```text
0 1 -1 -1
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `l_series`

**In plain words:** Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.
- **Call:** `int32_t rm_elliptic_l_series(const int64_t *coeffs, size_t n, double s, rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const int64_t *` | none | The coefficients; index i is the number i + 1. | Must not be null. |
| `n` | `size_t` | none | The count of values (or the number to test). | See the Rust limits. |
| `s` | `double` | none | The real number s. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
int64_t c[4] = {1, -2, -1, 2};
rm_elliptic_l_value v;
int32_t code = rm_elliptic_l_series(c, 4, 6.0, &v, NULL);
printf("%d %.17g %d\n", (int)code, v.value, v.tail_bound > 0.0 ? 1 : 0);
```
```text
0 0.96786653913751719 1
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `l_value_at_1`

**In plain words:** Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).
- **Call:** `int32_t rm_elliptic_l_value_at_1(const int64_t *coeffs, size_t n, uint64_t conductor, int32_t root_number, rm_elliptic_l_value *out, rm_elliptic_error_detail *detail);`
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | `const int64_t *` | none | The coefficients; index i is the number i + 1. | Must not be null. |
| `n` | `size_t` | none | The count of values (or the number to test). | See the Rust limits. |
| `conductor` | `uint64_t` | none | The conductor N. | See the Rust limits. |
| `root_number` | `int32_t` | none | 1 or -1. | See the Rust limits. |

- **Result:** Written to `*out` (or the return value for a function without a status code). The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 1 plus 256 times the position of the argument): an input is outside its limits, for example p is not prime.
  - `no_convergence` (code 4): the count did not settle.
  - `null_pointer` (code 5 plus 256 times the position): a pointer is null.
- **Example:** the first number is the status code.
```c
int64_t c[4] = {1, -2, -1, 2};
rm_elliptic_l_value v;
int32_t code = rm_elliptic_l_value_at_1(c, 4, 11, 1, &v, NULL);
printf("%d %.17g\n", (int)code, v.value);
```
```text
0 0.25380437606864226
```
- **Method:** The same Rust function as in the other languages; see `docs/expansion/curves-over-prime-fields.md`.

### `ellipk_batch`

[`ellipk_batch`](#ellipk_batch)

**In plain words:** Fill a table with the values of `ellipk`, one value for each input row.

**Call:**

```text
int32_t rm_elliptic_ellipk_batch(const double *input, size_t len, double *out, size_t out_len, size_t *first_error, rm_elliptic_error_detail *detail);
```

**Inputs:** Input and output double buffers with equal lengths. Nonempty buffers must be aligned, valid and disjoint. `first_error` is required; `detail` may be null. Empty input and output may be null.

**Result:** Every row is filled. `first_error` receives `SIZE_MAX` on success or the first failed index.

**Errors:** Length and null-pointer errors write no output. A scalar error writes NaN at its row, processes the remaining rows, and returns the original scalar status and detail.

**Method:** Call `ellipk` in scalar order, retaining its bits. See [batch methods](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/methods/batch.md).
**Example:**

```c
#include <stdio.h>
#include "ricemath_elliptic.h"
int main(void) {
    const double input[] = {0.0, 0.5};
    double output[2];
    size_t first;
    int status = rm_elliptic_ellipk_batch(input, 2, output, 2, &first, NULL);
    printf("%d %d\n", status, first == SIZE_MAX);
    return status;
}
```
```text
0 1
```


### `ellipe_batch`

[`ellipe_batch`](#ellipe_batch)

**In plain words:** Fill a table with the values of `ellipe`, one value for each input row.

**Call:**

```text
int32_t rm_elliptic_ellipe_batch(const double *input, size_t len, double *out, size_t out_len, size_t *first_error, rm_elliptic_error_detail *detail);
```

**Inputs:** Input and output double buffers with equal lengths. Nonempty buffers must be aligned, valid and disjoint. `first_error` is required; `detail` may be null. Empty input and output may be null.

**Result:** Every row is filled. `first_error` receives `SIZE_MAX` on success or the first failed index.

**Errors:** Length and null-pointer errors write no output. A scalar error writes NaN at its row, processes the remaining rows, and returns the original scalar status and detail.

**Method:** Call `ellipe` in scalar order, retaining its bits. See [batch methods](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/methods/batch.md).
**Example:**

```c
#include <stdio.h>
#include "ricemath_elliptic.h"
int main(void) {
    const double input[] = {0.0, 0.5};
    double output[2];
    size_t first;
    int status = rm_elliptic_ellipe_batch(input, 2, output, 2, &first, NULL);
    printf("%d %d\n", status, first == SIZE_MAX);
    return status;
}
```
```text
0 1
```


### `nome_batch`

[`nome_batch`](#nome_batch)

**In plain words:** Fill a table with the values of `nome`, one value for each input row.

**Call:**

```text
int32_t rm_elliptic_nome_batch(const double *input, size_t len, double *out, size_t out_len, size_t *first_error, rm_elliptic_error_detail *detail);
```

**Inputs:** Input and output double buffers with equal lengths. Nonempty buffers must be aligned, valid and disjoint. `first_error` is required; `detail` may be null. Empty input and output may be null.

**Result:** Every row is filled. `first_error` receives `SIZE_MAX` on success or the first failed index.

**Errors:** Length and null-pointer errors write no output. A scalar error writes NaN at its row, processes the remaining rows, and returns the original scalar status and detail.

**Method:** Call `nome` in scalar order, retaining its bits. See [batch methods](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/methods/batch.md).
**Example:**

```c
#include <stdio.h>
#include "ricemath_elliptic.h"
int main(void) {
    const double input[] = {0.0, 0.5};
    double output[2];
    size_t first;
    int status = rm_elliptic_nome_batch(input, 2, output, 2, &first, NULL);
    printf("%d %d\n", status, first == SIZE_MAX);
    return status;
}
```
```text
0 1
```


### `parameter_from_nome_batch`

[`parameter_from_nome_batch`](#parameter_from_nome_batch)

**In plain words:** Fill a table with the values of `parameter_from_nome`, one value for each input row.

**Call:**

```text
int32_t rm_elliptic_parameter_from_nome_batch(const double *input, size_t len, double *out, size_t out_len, size_t *first_error, rm_elliptic_error_detail *detail);
```

**Inputs:** Input and output double buffers with equal lengths. Nonempty buffers must be aligned, valid and disjoint. `first_error` is required; `detail` may be null. Empty input and output may be null.

**Result:** Every row is filled. `first_error` receives `SIZE_MAX` on success or the first failed index.

**Errors:** Length and null-pointer errors write no output. A scalar error writes NaN at its row, processes the remaining rows, and returns the original scalar status and detail.

**Method:** Call `parameter_from_nome` in scalar order, retaining its bits. See [batch methods](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/methods/batch.md).
**Example:**

```c
#include <stdio.h>
#include "ricemath_elliptic.h"
int main(void) {
    const double input[] = {0.0, 0.5};
    double output[2];
    size_t first;
    int status = rm_elliptic_parameter_from_nome_batch(input, 2, output, 2, &first, NULL);
    printf("%d %d\n", status, first == SIZE_MAX);
    return status;
}
```
```text
0 1
```


## Errors

Code 0 (`RM_ELLIPTIC_OK`) means success. An error with a position is
`kind + 256 * (position + 1)`, where positions are zero-based C argument
positions. Without a position it is just `kind`.

| Kind | Name | Meaning |
|---|---|---|
| 0 | `ok` | Success. |
| 1 | `invalid_input` | An input is nonfinite or outside the domain. |
| 2 | `unsupported` | Valid input outside the implemented range. |
| 3 | `no_value` | No finite result of the requested type. |
| 4 | `no_convergence` | Iteration limit reached. |
| 5 | `null_pointer` | A required pointer is null. |
| 6 | `panic` | An internal panic was caught with `std`. |
| 7 | `unknown_error` | A core error variant unknown to this interface. |

For a core input error, look up its name in the C parameter list: `m`, `u`,
`z`, `q` and `tau` match the parameters with those names. A computed `q` in a
Weierstrass function has no C argument position. `no_value` and `no_convergence`
have no position. For theta3 with q = 0.7, q is argument 1, so its unsupported
code is `2 + 256*(1+1) = 514`. For ellipk(1), the pole gives `no_value`, code 3,
with no position. Decode a position only when `code / 256 != 0`, as
`code / 256 - 1`.

`rm_elliptic_error_kind(code)` extracts the kind. Pass the full code to
`rm_elliptic_error_kind_name(code)` too; it returns the table's text (`unknown`
for an unrecognized kind). `rm_elliptic_version()` returns the crate version.
These returned texts are static and must not be freed.

Only success writes `*out`; errors leave it unchanged. Each required null
pointer is an error, even for a buffer of length zero. The first null in
parameter order determines the code; null checks precede conversions and core
checks. The optional `detail` pointer is the exception: null is allowed and
never produces `null_pointer`. Non-null pointers must be valid, aligned, and
writable for outputs (readable for inputs). The caller must prevent data races.
With `std`, a caught panic returns kind `panic`; without `std` there is no
panic catching. Core functions return errors rather than panicking.

The library is stateless and each call is thread safe. There is no stored error,
so a .NET async call or Java virtual thread cannot lose an error when its OS
thread changes. The core name and reason come back in the caller's struct;
the library stores nothing.

`rm_elliptic_error_detail` is the last argument's type, shared by both precisions.
Its size is 208 bytes, with the following byte offsets:

| Offset | Field | C type |
|---|---|---|
| 0 | `code` | `int32_t` (the full return code) |
| 4 | `set` | `uint32_t` |
| 8 | `expected` | `uint64_t` |
| 16 | `found` | `uint64_t` |
| 24 | `index` | `uint64_t` |
| 32 | `expected_value` | `double` |
| 40 | `found_value` | `double` |
| 48 | `field` | `char[32]` |
| 80 | `reason` | `char[128]` |

The `set` bits are 1 for `expected`, 2 for `found`, 4 for `index`, 8 for
`expected_value`, and 16 for `found_value` (the header's `RM_ELLIPTIC_DETAIL_*`
constants). A numeric field without its bit is zero. No error of this crate
sets a bit now. `field` is the core name, while the code gives the C argument;
for a null pointer it names that pointer. An absent name is an empty string.
`reason` is the core reason text. The texts are cut to at most 31 and 127 bytes,
respectively, at UTF-8 character boundaries, and are always 0-terminated.
They are arrays in the caller's struct, not separately allocated strings.

A non-null detail is filled on error and is all zero on success. Use one struct
for each call in progress, with no overlap with another argument; the library
does not check overlap. `rm_elliptic_theta_q_max`, `rm_elliptic_reduce_max_steps`,
`rm_elliptic_error_kind`, `rm_elliptic_error_kind_name`, and `rm_elliptic_version`
have no `detail` argument.

## Number types

- `double` is for the names without a suffix. `float` is for the names that end in `_f32`.
- `rm_elliptic_complex` holds `double re, im`. `rm_elliptic_complex_f32` holds `float re, im`. Complex inputs are passed by value.
- The result structs are `rm_elliptic_sn_cn_dn`, `rm_elliptic_sn_cn_dn_complex`, `rm_elliptic_theta` and `rm_elliptic_reduced`. Each has an `_f32` counterpart. The matrix integers are `int64_t` and `eta_root` is `uint8_t` in both precisions.
- Pointers: a required pointer must not be null. The optional `detail` pointer may be null. You own all the memory. The library keeps no pointer after the call. The texts that the library returns (`rm_elliptic_error_kind_name`, `rm_elliptic_version`) are static: do not free them.
- Each call is thread safe. The library has no stored state.
- **Forms for whole numbers and ratios.** Most functions with a real input also have an `_ratio` form and an `_i64` form. `rm_ratio` holds `int64_t num` and `int64_t den`. The `_ratio` form takes an `rm_ratio` for each real input, and the `_i64` form takes an `int64_t` for each real input. Both give the result of the plain function as `double`. A ratio is rounded one time to `double`. A whole number that `double` cannot hold (above 2^53) is an error with the kind `invalid_input`; it is not rounded. A denominator of 0 is also `invalid_input`. You need the `_i64` form because C changes an `int64_t` to `double` with no message, also above 2^53. An `int32_t` goes into the `_i64` form with no loss. The function `l_series` has `_ratio` and `_i64` forms but no `_f32` form, because its result struct has only a double form. The functions with no real input (for example `l_coefficients`, `l_value_at_1`, `frobenius_trace`, `is_prime` and the point functions) have no such forms. The list of each form of each function is in `docs/number-forms.tsv`.

```c
float small;
int32_t code = rm_elliptic_ellipk_f32(0.5f, &small, NULL);
printf("%d %.9g\n", (int)code, (double)small);
double k;
rm_ratio third = {1, 3};
code = rm_elliptic_ellipk_ratio(third, &k, NULL);
printf("%d %.17g\n", (int)code, k);
code = rm_elliptic_ellipk_i64(0, &k, NULL);
printf("%d %.17g\n", (int)code, k);
rm_ratio big = {9007199254740993LL, 1};
code = rm_elliptic_ellipk_ratio(big, &k, NULL);
printf("%d %s\n", (int)code, rm_elliptic_error_kind_name(rm_elliptic_error_kind(code)));
```
```text
0 1.8540746
0 1.7339168852579347
0 1.5707963267948966
257 invalid_input
```

The parameter convention is `m = k^2`. Theta uses `q = exp(i pi tau)`, with the
principal fourth root for theta1 and theta2; the modular q-series use
`exp(2 pi i tau)`. Theta requires `|q| <= rm_elliptic_theta_q_max()`;
a larger valid nome gives `unsupported` at `q`.
The two constant functions are `double rm_elliptic_theta_q_max(void)` (0.6)
and `size_t rm_elliptic_reduce_max_steps(void)` (1000).

## Accuracy

The project compared the functions in the table with high-precision reference values from mpmath at 60 decimal digits. It also checked values from SciPy for the complete integrals and real Jacobi functions. The table shows the largest measured error divided by `eps * scale`, where `eps` is 2^-52 for `double` and 2^-23 for `float`. The value is a measurement. It is not a promise for every input. The C library gives the same bits as the Rust crate, so these numbers hold for C. See the [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json).

| Function | `double` (f64) | `float` (f32) |
|---|---|---|
| `ellipk` | 1.635e+00 | 1.092e+00 |
| `ellipe` | 2.433e+01 | 2.816e+01 |
| `nome` | 1.784e+00 | 1.551e+00 |
| `parameter_from_nome` | 7.500e+00 | 7.000e+00 |
| `jacobi_sn` | 1.461e+00 | 1.695e+00 |
| `jacobi_cn` | 1.814e+04 | 4.410e+01 |
| `jacobi_dn` | 1.620e+04 | 3.120e+01 |
| `jacobi_am` | 1.018e+01 | 1.446e+00 |
| `jacobi_sn_complex` | 1.017e+00 | 1.011e+00 |
| `jacobi_cn_complex` | 7.004e-01 | 1.374e+00 |
| `jacobi_dn_complex` | 9.587e-01 | 1.592e+00 |
| `theta1` | 1.002e+00 | 1.192e+00 |
| `theta2` | 9.642e-01 | 2.307e+00 |
| `theta3` | 1.075e+00 | 1.188e+00 |
| `theta4` | 1.075e+00 | 1.081e+00 |
| `dedekind_eta` | 2.893e+00 | 3.521e+00 |
| `eisenstein_e4` | 9.888e-01 | 5.880e-01 |
| `eisenstein_e6` | 5.366e-01 | 2.984e-01 |
| `modular_discriminant` | 3.844e+00 | 5.675e+00 |
| `klein_j` | 9.481e+00 | 1.778e+00 |
| `reduce_tau` | 4.063e-01 | 2.228e-01 |

The largest error in this table is 18,140 times `eps * scale` for `double`, and 44.1 times `eps * scale` for `float`. Both occur in `jacobi_cn`. Here `eps` is the spacing of numbers near 1. The scale accounts for the size of the answer and its sensitivity to input rounding. Small values of cn near an odd multiple of K can lose more digits. These measurements cover the functions listed above. The report does not give a measured maximum for the additional functions on this page.

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

This section is optional. It uses a second header, `ricemath_elliptic_uncertain.h`, that includes the plain header and does not change it. A measured input has a value and a standard deviation (`std_dev`). The uncertain call gives the same value as the plain call and the `std_dev` of the result.

The types are `rm_measured` (input: `double value, std_dev`) and `rm_measured_out` (output: `double value, std_dev; int32_t note`). The `float` forms are `rm_measured_f32` and `rm_measured_out_f32`. Each function in the table of the scope page has three forms: the plain name, the name with `_u` (and `_f32_u`), and the name with `_propagate`.

The plain call and the uncertain call side by side. The `std_dev` of an input is zero when the input is exact.

```c
#include <stdio.h>
#include "ricemath_elliptic_uncertain.h"

int main(void)
{
    double plain = 0;
    rm_measured_out out;
    rm_measured m = { 0.5, 0.01 };
    int32_t code = rm_elliptic_ellipk(0.5, &plain, NULL);
    if (code != 0) {
        return 1;
    }
    code = rm_elliptic_ellipk_u(m, &out, NULL);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("plain K = %.10g\n", plain);
    printf("K = %.10g, std_dev = %.6g, note = %d\n", out.value, out.std_dev, (int)out.note);
    return 0;
}
```

```text
plain K = 1.854074677
K = 1.854074677, std_dev = 0.00847213, note = 0
```

### How to read `note`

After each call, read `note`. A call with a warning, or with some outputs unavailable, still returns status 0.

- `note` is 0: nothing to report.
- Otherwise `note` is `kind + 256 * (input position + 1)`. The input position is zero-based.
- Kind 1 (`RM_ELLIPTIC_NOTE_NEAR_LIMIT`): the result is valid, but an input is near the edge of its range or at a seam.
- Kind 2 (`RM_ELLIPTIC_NOTE_UNAVAILABLE`): `value` and `std_dev` are NaN.

`rm_elliptic_note_text(note)` gives a text for any `note`. The text is static; do not free it.

The next example has `m` = 0.99 with `std_dev` 0.01. K has a pole at `m` = 1, so the call warns about input 0.

```c
#include <stdio.h>
#include "ricemath_elliptic_uncertain.h"

int main(void)
{
    rm_measured_out out;
    rm_measured m = { 0.99, 0.01 };
    int32_t code = rm_elliptic_ellipk_u(m, &out, NULL);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    if (out.note != 0) {
        int32_t kind = out.note % 256;
        int32_t position = out.note / 256 - 1;
        printf("note %d: kind %d, input %d: %s\n", (int)out.note, (int)kind,
               (int)position, rm_elliptic_note_text(out.note));
    }
    printf("K = %.10g, std_dev = %.6g\n", out.value, out.std_dev);
    return 0;
}
```

```text
note 257: kind 1, input 0: near_limit: the result is valid
K = 3.695637363, std_dev = 0.494463
```

### Errors of the uncertain calls

The error codes of the Errors section apply. Three kinds are new: `bad_std_dev` (8, a `std_dev` that is negative, infinite or NaN; the `detail` field is `std_dev`), `bad_correlation` (9) and `unavailable` (10, no output has an uncertain value). An error writes nothing to the outputs.

### The `_propagate` form

The `_propagate` form is the lower-level call. It takes arrays: `value` and `std_dev` (one entry per input), an optional `corr` matrix (inputs x inputs, row-major; NULL means independent inputs), and writes `out_value`, `out_std_dev`, `out_note` and an optional `out_grad` (outputs x inputs, row-major; NULL to skip). `detail` may be NULL. The example links the two inputs of `ellipf` with a correlation of 0.5.

```c
#include <stdio.h>
#include "ricemath_elliptic_uncertain.h"

int main(void)
{
    double value[2] = { 0.7, 0.5 };
    double std_dev[2] = { 0.01, 0.02 };
    double corr[4] = { 1.0, 0.5, 0.5, 1.0 };
    double out_value = 0, out_std_dev = 0, grad[2] = { 0, 0 };
    int32_t note = 0;
    int32_t code = rm_elliptic_ellipf_propagate(value, std_dev, corr, &out_value,
                                                &out_std_dev, &note, grad, NULL);
    if (code != 0) {
        printf("error code %d\n", (int)code);
        return 1;
    }
    printf("F = %.10g, std_dev = %.6g, note = %d\n", out_value, out_std_dev, (int)note);
    printf("dF/dphi = %.6g, dF/dm = %.6g\n", grad[0], grad[1]);
    return 0;
}
```

```text
F = 0.7287703057, std_dev = 0.0119262, note = 0
dF/dphi = 1.12332, dF/dm = 0.0641215
```

## Forms with uncertainty that are not in this language yet

These Rust forms return marginal real-field deviations or measure the Euler exponent.
The C interface and its language bindings expose these forms in a separate update.

| Rust name | Reason |
| --- | --- |
| `euler_factor_u` | not exported, the C form comes with its own task. |
| `l_series_u` | not exported, the C form comes with its own task. |
| `jacobi_sn_cn_dn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_sn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_cn_complex_u` | not exported, the C form comes with its own task. |
| `jacobi_dn_complex_u` | not exported, the C form comes with its own task. |

## Release notes

- **Unreleased:** the C library is in this repository. It is in no package registry. Build it from a checkout, as the Install section says.
- **Unreleased documentation:** each C function has its own plain-language section. This page includes checked examples.
- **0.1.0 (2026-12-07):** the first release of the crate, with 23 functions in `f32` and `f64`.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

The integration test `capi/tests/user_page.rs` extracts every C example above. It compiles the examples as C99, runs them through the C library, and compares each output with the next text block. It also checks every public declaration and each section label.

### Export overview

The following table lists the main math functions and `rm_elliptic_automorphy_factor`.
Names omit the common `rm_elliptic_` prefix. All have an `_f32` version.
Arguments below omit the final output pointer and optional detail pointer;
“real” means `double` and “complex” means `rm_elliptic_complex` in the f64 API.

| Rust module | Function | Input arguments in order | Result in `*out` |
|---|---|---|---|
| `complete` | `ellipk` | real `m` | Real complete first-kind integral K(m). |
| `complete` | `ellipe` | real `m` | Real complete second-kind integral E(m). |
| `nome` | `nome` | real `m` | Real elliptic nome q(m). |
| `nome` | `parameter_from_nome` | real `q` | Real parameter m(q). |
| `jacobi` | `jacobi_sn` | real `u, m` | Real Jacobi sn(u\|m). |
| `jacobi` | `jacobi_cn` | real `u, m` | Real Jacobi cn(u\|m). |
| `jacobi` | `jacobi_dn` | real `u, m` | Real Jacobi dn(u\|m). |
| `jacobi` | `jacobi_am` | real `u, m` | Real continuous amplitude, radians. |
| `jacobi` | `jacobi_sn_cn_dn` | real `u, m` | `rm_elliptic_sn_cn_dn`. |
| `jacobi_complex` | `jacobi_sn_complex` | complex `z`, real `m` | Complex Jacobi sn(z\|m). |
| `jacobi_complex` | `jacobi_cn_complex` | complex `z`, real `m` | Complex Jacobi cn(z\|m). |
| `jacobi_complex` | `jacobi_dn_complex` | complex `z`, real `m` | Complex Jacobi dn(z\|m). |
| `jacobi_complex` | `jacobi_sn_cn_dn_complex` | complex `z`, real `m` | `rm_elliptic_sn_cn_dn_complex`. |
| `theta` | `theta1` | complex `z, q` | Complex Jacobi theta1(z,q). |
| `theta` | `theta2` | complex `z, q` | Complex Jacobi theta2(z,q). |
| `theta` | `theta3` | complex `z, q` | Complex Jacobi theta3(z,q). |
| `theta` | `theta4` | complex `z, q` | Complex Jacobi theta4(z,q). |
| `eta` | `dedekind_eta` | complex `tau` | Complex Dedekind eta(tau). |
| `eta` | `eisenstein_e2` | complex `tau` | Complex normalized quasi-modular Eisenstein E2. |
| `modular` | `eisenstein_e4` | complex `tau` | Complex normalized Eisenstein E4. |
| `modular` | `eisenstein_e6` | complex `tau` | Complex normalized Eisenstein E6. |
| `modular` | `modular_discriminant` | complex `tau` | Complex discriminant Delta = eta^24. |
| `modular` | `klein_j` | complex `tau` | Complex Klein j, with j(i) = 1728. |
| `modular` | `weierstrass_g2` | complex `tau` | Complex invariant g2 for periods 1, tau. |
| `modular` | `weierstrass_g3` | complex `tau` | Complex invariant g3 for periods 1, tau. |
| `modular` | `weierstrass_p` | complex `z, tau` | Complex Weierstrass p for periods 1, tau. |
| `modular` | `weierstrass_p_prime` | complex `z, tau` | Complex derivative of p with respect to z. |
| `modular_group` | `reduce_tau` | complex `tau` | `rm_elliptic_reduced`, the fundamental-domain reduction. |
| `modular_group` | `automorphy_factor` | `const rm_elliptic_reduced *r`, complex `tau` | Complex c*tau+d at the original tau. |
| `complete` | `carlson_rf` | real `x, y, z` | Real Carlson RF(x,y,z). |
| `complete` | `carlson_rd` | real `x, y, z` | Real Carlson RD(x,y,z). |
| `complete` | `carlson_rc` | real `x, y` | Real Carlson RC(x,y). |
| `complete` | `ellipf` | real `phi, m` | Real incomplete first-kind integral F(phi\|m). |
| `complete` | `ellipe_incomplete` | real `phi, m` | Real incomplete second-kind integral E(phi\|m). |
| `complete` | `carlson_rj` | real `x, y, z, p` | Real Carlson RJ(x,y,z,p). |
| `complete` | `carlson_rg` | real `x, y, z` | Real Carlson RG(x,y,z). |
| `complete` | `ellippi` | real `n, m` | Real complete third-kind integral Pi(n\|m). |
| `complete` | `ellippi_incomplete` | real `n, phi, m` | Real incomplete third-kind integral Pi(n;phi\|m). |
| `jacobi` | `jacobi_sn_cn_dn_any_m` | real `u, m` | Jacobi sn, cn, dn for every finite parameter m. |
| `jacobi` | `jacobi_sn_any_m` | real `u, m` | Jacobi sn for every finite parameter m. |
| `jacobi` | `jacobi_cn_any_m` | real `u, m` | Jacobi cn for every finite parameter m. |
| `jacobi` | `jacobi_dn_any_m` | real `u, m` | Jacobi dn for every finite parameter m. |
| `jacobi` | `jacobi_arcsn` | real `x, m` | Principal inverse Jacobi sn, in [-K, K]. |
| `jacobi` | `jacobi_arccn` | real `x, m` | Principal inverse Jacobi cn, in [0, 2K]. |
| `jacobi` | `jacobi_arcdn` | real `x, m` | Principal inverse Jacobi dn, in [0, K]. |
| `jacobi` | `jacobi_epsilon` | real `u, m` | Jacobi epsilon E(am(u | m) | m). |
| `jacobi` | `jacobi_zeta` | real `u, m` | Jacobi zeta: epsilon minus u E(m)/K(m). |

The appended `rm_elliptic_theta1_prime` through `rm_elliptic_theta4_prime` exports
(and their `_f32` versions) take complex `z`, complex nome `q`, an output pointer
and optional error detail. They differentiate with respect to `z` and use the
same principal branch, input checks and `|q| <= 0.6` limit as the theta values.

`rm_elliptic_theta_tau(z, tau, out, detail)` and its `_f32` version instead take
an upper-half-plane `tau`. They support nomes above 0.6 by modular transformation
and preserve the continuous root `exp(i*pi*tau/4)`. Their output types are
`rm_elliptic_theta` and `rm_elliptic_theta_f32`, with complex fields `theta1`,
`theta2`, `theta3`, `theta4` in that order. Null outputs and failing inputs follow
the existing error and output-preservation rules.

The appended `rm_elliptic_weierstrass_zeta(z, tau, out, detail)` and
`rm_elliptic_weierstrass_sigma(z, tau, out, detail)` exports and their `_f32`
versions take finite complex `z` and upper-half-plane `tau`, for periods 1 and
`tau`. Zeta is quasi-periodic and returns `no_value` at lattice poles. Sigma
is normalized by `sigma(z) ~ z` and returns zero at lattice points. Both use
complex outputs, optional error detail, and the usual output-preservation rules.

The appended `rm_elliptic_eisenstein_e2(tau, out, detail)` and its `_f32` twin
return normalized quasimodular E2. The complex `tau` must have positive imaginary
part. Output and per-call error details follow the same rules as the other series.



### Build and link

Build the static and shared libraries with the default `std` feature:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
```

On Linux, compile and link a C99 program with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its runtime search path:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_elliptic_modular_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller, the gate builds the static library without `std`:

```sh
cargo rustc --offline --locked -j 2 --release -p ricemath-elliptic-modular-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
```

The target must be installed. Link the resulting archive from
`target/thumbv7em-none-eabihf/release/` with the firmware's native toolchain.
For `no_std` on a target whose OS is `none`, the library supplies a panic handler
that spins forever. Link only one Rust static library into the firmware image;
combine any Rust components before making that archive.

As [docs/platforms.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/platforms.md) describes, `release-ci.yml` runs the gate,
including the C smoke test, on `ubuntu-latest`. Its native jobs build and run the
C smoke test on `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), and
`ubuntu-24.04-arm` (Linux aarch64). The platform page records no run results yet.
Its emulated jobs test the root Rust crate, not the C smoke program.

The name is `rm_elliptic_<function>` for f64 (`double`); append `_f32` for f32
(`float`). Arguments are in the order of the Rust function, then `out`, then
`detail`. Each fallible function returns an `int32_t` code. For example,
`rm_elliptic_ellipk(m, &value, NULL)` writes a `double` on success.

The four model structs have these fields in declaration order:

| C type (f64) | Fields and meaning |
|---|---|
| `rm_elliptic_complex` | `double re, im`; complex inputs are passed by value. |
| `rm_elliptic_sn_cn_dn` | `double sn, cn, dn`; the three real Jacobi values. |
| `rm_elliptic_sn_cn_dn_complex` | Complex `sn, cn, dn`; the three complex Jacobi values. |
| `rm_elliptic_reduced` | Complex `tau`; `int64_t a, b, c, d`; `uint8_t eta_root`. The reduced point is `(a*tau+b)/(c*tau+d)` using the input tau; the eta root is `exp(i*pi*eta_root/12)`. |

Each has an `_f32` counterpart: real fields become `float` and complex fields
use `rm_elliptic_complex_f32`; matrix integers and `eta_root` retain their types.
Use the generated declarations for alignment and padding.
The methods and operators of Rust `Complex` are left out: C callers supply
complex arithmetic themselves.

### Example

[capi/examples/example.c](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/capi/examples/example.c) is a C99 program using only
the C standard library and this header. The gate compiles it with static and
shared linking and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
ellipk: 1.8540746773013717
ellipe: 1.3506438810476753
nome: 0.043213918263772251
jacobi_sn_cn_dn: 0.2934127331684554 0.95598586182778711 0.97824050417436126
theta3: 1.2001458155453337 -0.0080318493948845285
klein_j: 1728.0000000000036 0
reduce_tau: -0.30769230769230765 1.5384615384615379 -4 1 3 -1 20
ellipk_f32: 1.8540746
theta3 error: code=514 kind=2 name=unsupported position=1 field=q reason=modulus exceeds THETA_Q_MAX
ellipk error: code=3 kind=3 name=no_value
```


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
