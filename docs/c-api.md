# ricemath-elliptic-modular, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

The C library is a thin layer over the Rust crate. It has no formulas of its own. Each result has the same bits as the Rust result for the same input and precision. The header also works in C++.

## Install

The C library is in this repository. It is in no package registry, so you build it from a checkout.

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

Each function name below links to its section. Every function has a single precision version with the suffix `_f32`.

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

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `int32_t rm_elliptic_ellipk(double m, double *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_ellipk_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | finite and at most 1. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The value is above 0; it is pi/2 at `m` = 0. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `no_value` (code 3): `m` is 1, where the value is infinite. Use an `m` below 1.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_ellipe_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | finite and at most 1. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. It is pi/2 at `m` = 0 and 1 at `m` = 1. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_nome_f32(float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_parameter_from_nome_f32(float q, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` (by value) | none | The nome. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `qr`): `q` is not from 0 to 1. Give `q` from 0 to 1.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_sn_cn_dn_f32(float u, float m, rm_elliptic_sn_cn_dn_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_sn_cn_dn` with the fields `sn`, `cn` and `dn`, all `double`, no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_sn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_cn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_dn_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_am_f32(float u, float m, float *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `double` (by value) | none | The argument. | any finite number. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `double`, no unit. Written to `*out`. The unit is radians. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `u`): `u` is not finite. Give a finite `u`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_sn_cn_dn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_sn_cn_dn_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_sn_cn_dn_complex` with the fields `sn`, `cn` and `dn`; each is a `rm_elliptic_complex`. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_sn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_cn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_jacobi_dn_complex_f32(rm_elliptic_complex_f32 z, float m, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `m` | `double` (by value) | none | The parameter. | 0 to 1, both included. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `m`): `m` is not from 0 to 1. Give `m` from 0 to 1.
  - `no_value` (code 3): `z` is at a pole (a point where the value is infinite), or the result is not finite. Move `z`.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_theta1_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 770, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_theta2_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 770, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_theta3_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 770, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_theta4_f32(rm_elliptic_complex_f32 z, rm_elliptic_complex_f32 q, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `rm_elliptic_complex` (by value) | none | The point. | both parts finite. |
| `q` | `rm_elliptic_complex` (by value) | none | The nome. | the size of q is at most 0.6 (`rm_elliptic_theta_q_max()`). |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `z`): A part of `z` is not finite. Give a finite `z`.
  - `invalid_input` (code 513, argument `q`): A part of `q` is not finite, or the size of `q` is 1 or more. Give a finite `q` with a size below 1.
  - `unsupported` (code 770, argument `q`): the size of `q` is more than 0.6. Give a `q` of size 0.6 or less.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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

### `dedekind_eta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `int32_t rm_elliptic_dedekind_eta(rm_elliptic_complex tau, rm_elliptic_complex *out, rm_elliptic_error_detail *detail);`
  Single precision: `int32_t rm_elliptic_dedekind_eta_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_eisenstein_e4_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_eisenstein_e6_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_modular_discriminant_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_klein_j_f32(rm_elliptic_complex_f32 tau, rm_elliptic_complex_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_complex` with the fields `re` (real part) and `im` (imaginary part), no unit. The value is 1728 at tau = i. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
  Single precision: `int32_t rm_elliptic_reduce_tau_f32(rm_elliptic_complex_f32 tau, rm_elliptic_reduced_f32 *out, rm_elliptic_error_detail *detail);` (`float` and `rm_elliptic_complex_f32` replace `double` and `rm_elliptic_complex`; the limits are the same).
- **Inputs:** the pointer `out` must be valid. The library does not keep any pointer, and you own all the memory.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `rm_elliptic_complex` (by value) | none | The point in the upper half plane. | finite; the imaginary part is above 0. |
| `out` | pointer to the result type | see Result | Receives the result on success. | Must not be null. |
| `detail` | `rm_elliptic_error_detail *` | none | Receives the error detail. | May be null. |

- **Result:** `rm_elliptic_reduced` with these fields: `tau` (`rm_elliptic_complex`, the reduced point); `a`, `b`, `c`, `d` (`int64_t`, the whole numbers of the matrix); `eta_root` (`uint8_t`, from 0 to 23, the eta root is exp(i*pi*eta_root/12)). The reduced point is (a*tau+b)/(c*tau+d), with the input tau. The return value is the status code: 0 is success. On an error, `*out` does not change.
- **Errors:** the return value is not 0. Read the kind with `rm_elliptic_error_kind(code)`.
  - `invalid_input` (code 257, argument `tau`): A part of `tau` is not finite, or the imaginary part is 0 or less. Give a finite `tau` with an imaginary part above 0.
  - `unsupported` (code 2 + 256 = 258, argument `tau`): the point is so far from the origin that a whole number of the reduction does not fit. Give a `tau` closer to the origin.
  - `no_value` (code 3): the reduced point or the result is not finite. Use a smaller imaginary part, or `double`.
  - `no_convergence` (code 4): the iteration did not settle. Check the input.
  - `null_pointer` (code 5, plus the argument position): `out` is null. Give a valid pointer.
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
- **Errors:** `null_pointer` (code 5, plus the argument position) when `r` or `out` is null. Give valid pointers. The calculation itself gives no other error.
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

## More functions

The following table lists the 46 functions and `rm_elliptic_automorphy_factor`.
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

The parameter convention is `m = k^2`. Theta uses `q = exp(i pi tau)`, with the
principal fourth root for theta1 and theta2; the modular q-series use
`exp(2 pi i tau)`. Theta requires `|q| <= rm_elliptic_theta_q_max()`;
a larger valid nome gives `unsupported` at `q`.
The two constant functions are `double rm_elliptic_theta_q_max(void)` (0.6)
and `size_t rm_elliptic_reduce_max_steps(void)` (1000).

## Accuracy

The project compared each function with high-precision reference values. The table shows the largest measured error divided by `eps * scale`, where `eps` is 2^-52 for `double` and 2^-23 for `float`. The value is a measurement. It is not a promise for every input. The C library gives the same bits as the Rust crate, so these numbers hold for C. See the [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json).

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

## Release notes

- **Unreleased:** the C library is in this repository. It is in no package registry. Build it from a checkout, as the Install section says.
- **0.1.1 (2026-12-08):** the C library has the same version as the Rust crate, 0.1.1. `rm_elliptic_version()` returns it.
- **0.1.0 (2026-12-07):** the first release of the crate, with 23 functions in `f32` and `f64`.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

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

As [docs/platforms.md](platforms.md) describes, `release-ci.yml` runs the gate,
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

[capi/examples/example.c](../capi/examples/example.c) is a C99 program using only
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
