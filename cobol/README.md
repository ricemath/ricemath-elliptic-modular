# ricemath-elliptic-modular for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

## What it does

This COBOL binding calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
You CALL a function with a number. It gives back a status code and the value. The status code tells you when the input is not valid.
The binding is for GnuCOBOL 3 or later. It calls the C library of this project.

## Install

The binding is in no package registry. You build it from the source.
You need GnuCOBOL 3 or later (`cobc`), a C compiler, Git and Rust (with `cargo`). This page is tested on Linux only.

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular
cargo build --release -p ricemath-elliptic-modular-capi
cc -std=c99 -Icapi/include -c cobol/shim/rm_cobol.c -o rm_cobol.o
cobc -x -free -I cobol/copybooks -o pendulum cobol/examples/pendulum.cob rm_cobol.o \
  target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm
```

The folder `cobol/copybooks` holds `RMELLIPT.cpy`. Put `COPY RMELLIPT.` in the WORKING-STORAGE SECTION of your program. It gives you the status codes and the record layouts of the C library.
The file `cobol/shim/rm_cobol.c` holds a few small C functions. You need it only for the functions that take a complex number (see Inputs and results).

## Example

This finds the time of one swing of a pendulum that is 1 m long and starts at 90 degrees. It then finds sn, cn and dn at 0.5. The file is `cobol/examples/pendulum.cob`.

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PENDULUM.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMELLIPT.
01  WS-M       COMP-2.
01  WS-U       COMP-2.
01  WS-K       COMP-2.
01  WS-STATUS  BINARY-LONG.
01  WS-PERIOD  PIC 9V9(6).
01  WS-NUM     PIC 9V9(6).
01  WS-SHOW    PIC 9.9(6).
01  WS-SN-SHOW PIC 9.9(6).
01  WS-CN-SHOW PIC 9.9(6).
01  WS-DN-SHOW PIC 9.9(6).
PROCEDURE DIVISION.
    MOVE 0.5 TO WS-M
    CALL STATIC "rm_elliptic_ellipk" USING
        BY VALUE WS-M BY REFERENCE WS-K BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    IF WS-STATUS NOT = RM-OK
        DISPLAY "error code " WS-STATUS
        STOP RUN RETURNING 1
    END-IF
    COMPUTE WS-PERIOD ROUNDED = 4 * FUNCTION SQRT(1 / 9.81) * WS-K
    MOVE WS-PERIOD TO WS-SHOW
    DISPLAY WS-SHOW " s"
    MOVE 0.5 TO WS-U
    CALL STATIC "rm_elliptic_jacobi_sn_cn_dn" USING
        BY VALUE WS-U BY VALUE WS-M
        BY REFERENCE RM-SN-CN-DN BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    IF WS-STATUS NOT = RM-OK
        DISPLAY "error code " WS-STATUS
        STOP RUN RETURNING 1
    END-IF
    COMPUTE WS-NUM ROUNDED = RM-SN
    MOVE WS-NUM TO WS-SN-SHOW
    COMPUTE WS-NUM ROUNDED = RM-CN
    MOVE WS-NUM TO WS-CN-SHOW
    COMPUTE WS-NUM ROUNDED = RM-DN
    MOVE WS-NUM TO WS-DN-SHOW
    DISPLAY "sn=" WS-SN-SHOW " cn=" WS-CN-SHOW " dn=" WS-DN-SHOW
    STOP RUN.
```

The output is:

```text
2.367842 s
sn=0.470750 cn=0.882266 dn=0.942972
```

## How to read an error

Each function returns a status code. It is 0 when the call worked. Any other number is an error, and your program goes on. The result field is not changed when there is an error.

The code is the kind of the error, plus 256 times (the place of the input that is at fault, counted from 0, plus 1). Use `FUNCTION MOD(code, 256)` to get the kind:

- 1 `RM-INVALID-INPUT`: the input is not allowed.
- 2 `RM-UNSUPPORTED`: the input is valid, but this library does not compute it.
- 3 `RM-NO-VALUE`: there is no finite answer.
- 4 `RM-NO-CONVERGENCE`: the calculation did not settle.
- 5 `RM-NULL-POINTER`: you gave a null address.
- 6 `RM-PANIC` and 7 `RM-UNKNOWN-ERROR`: an internal fault. This should not happen.

The last input of each function is the error record `RM-ERROR-DETAIL`. You can give `BY REFERENCE OMITTED` when you do not want it. When it is there, `RM-DETAIL-FIELD` holds the name of the input that is at fault (a text that ends with a null byte) and `RM-DETAIL-REASON` holds a short text that says why. The record is all zero after a call that worked.

## Inputs and results

- Each input is one number. To use a list of numbers, call the function in a loop.
- A `double` is a `COMP-2` item. A `float` is a `COMP-1` item. An integer has the width of the C type: `BINARY-LONG` for 32 bits, `BINARY-DOUBLE` for 64 bits.
- A real number goes `BY VALUE`. A result and the error record go `BY REFERENCE`. Take the status with `RETURNING`.
- A complex number is two `COMP-2` items, real part first (`RM-COMPLEX` in the copybook). COBOL cannot pass a C struct by value. For these functions, CALL the function of the same name with the prefix `rmc_` instead of `rm_elliptic_`, for example `rmc_theta3`. It takes the complex inputs `BY REFERENCE`. These wrappers are in `cobol/shim/rm_cobol.c`. They exist for `dedekind_eta`, `eisenstein_e2`, `eisenstein_e4`, `eisenstein_e6`, `modular_discriminant`, `klein_j`, `weierstrass_g2`, `weierstrass_g3`, `weierstrass_p`, `weierstrass_p_prime`, `weierstrass_zeta`, `weierstrass_sigma`, `theta1` to `theta4`, `theta1_prime` to `theta4_prime`, `theta_tau`, `jacobi_sn_complex`, `jacobi_cn_complex`, `jacobi_dn_complex`, `jacobi_sn_cn_dn_complex`, `reduce_tau` and `automorphy_factor`.
- The single precision forms that end in `_f32` take `COMP-1` items. A complex number in single precision is two `COMP-1` items (`RM-COMPLEX-F32`). The `rmc_` wrappers exist for double precision only. The single precision functions that take a complex number by value cannot be called from COBOL.
- Angles are in radians. The other inputs and results have no unit.
- The parameter `m` is the square of the modulus `k`.
- A function that gives more than one value fills a record, for example `RM-SN-CN-DN`.
- `reduce_tau` fills `RM-REDUCED`: `tau`, `a`, `b`, `c`, `d`, `eta_root`. Give that record to `automorphy_factor`.
- `rm_elliptic_theta_q_max` and `rm_elliptic_reduce_max_steps` take no input and give the largest size of `q` for the theta functions and the step limit of `reduce_tau`. `rm_elliptic_version` gives a text address of the C library version.
- The C library takes no function as an input, so no call needs a `PROCEDURE-POINTER`.
- Every function of the C library that takes only real numbers can be called direct: `ellipk`, `ellipe`, `nome`, `parameter_from_nome`, the real Jacobi functions, the Carlson integrals, `ellipf`, `ellipe_incomplete`, `ellippi`, `ellippi_incomplete`, and the functions with `any_m`, `arcsn`, `arccn`, `arcdn`, `epsilon` and `zeta`.

## Complete elliptic integrals

### ellipk
C function `rm_elliptic_ellipk`, and `rm_elliptic_ellipk_f32` in single precision.  
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.  

**Inputs:** `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.  
**Result:** A real number greater than 0. It is pi/2 when `m` is 0.  
**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

### ellipe
C function `rm_elliptic_ellipe`, and `rm_elliptic_ellipe_f32` in single precision.  
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.  

**Inputs:** `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.  
**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.  
**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

## Nome

### nome
C function `rm_elliptic_nome`, and `rm_elliptic_nome_f32` in single precision.  
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.  

**Inputs:** `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.  
**It fails when:** `m` is not a number from 0 to 1.

### parameter_from_nome
C function `rm_elliptic_parameter_from_nome`, and `rm_elliptic_parameter_from_nome_f32` in single precision.  
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.  

**Inputs:** `q` (the nome, no unit): a real number from 0 to 1, including both.  
**Result:** A real number `m` from 0 to 1.  
**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

## Real Jacobi functions

### jacobi_sn_cn_dn
C function `rm_elliptic_jacobi_sn_cn_dn`, and `rm_elliptic_jacobi_sn_cn_dn_f32` in single precision.  
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.  

**Inputs:** `u` (the argument, no unit): any finite real number. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** Three real numbers: sn, cn and dn.  
**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

### jacobi_sn
C function `rm_elliptic_jacobi_sn`, and `rm_elliptic_jacobi_sn_f32` in single precision.  
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.  

**Inputs:** `u` (the argument, no unit): any finite real number. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A real number from -1 to 1.  
**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_cn
C function `rm_elliptic_jacobi_cn`, and `rm_elliptic_jacobi_cn_f32` in single precision.  
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.  

**Inputs:** `u` (the argument, no unit): any finite real number. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A real number from -1 to 1.  
**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_dn
C function `rm_elliptic_jacobi_dn`, and `rm_elliptic_jacobi_dn_f32` in single precision.  
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.  

**Inputs:** `u` (the argument, no unit): any finite real number. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A real number. It is never less than the square root of 1 - `m`.  
**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobi_am
C function `rm_elliptic_jacobi_am`, and `rm_elliptic_jacobi_am_f32` in single precision.  
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.  

**Inputs:** `u` (the argument, no unit): any finite real number. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A real number, in radians.  
**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

## Complex Jacobi functions

### jacobi_sn_cn_dn_complex
C function `rm_elliptic_jacobi_sn_cn_dn_complex`, and `rm_elliptic_jacobi_sn_cn_dn_complex_f32` in single precision.  
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** Three complex numbers: sn, cn and dn.  
**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

### jacobi_sn_complex
C function `rm_elliptic_jacobi_sn_complex`, and `rm_elliptic_jacobi_sn_complex_f32` in single precision.  
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A complex number.  
**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_cn_complex
C function `rm_elliptic_jacobi_cn_complex`, and `rm_elliptic_jacobi_cn_complex_f32` in single precision.  
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A complex number.  
**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobi_dn_complex
C function `rm_elliptic_jacobi_dn_complex`, and `rm_elliptic_jacobi_dn_complex_f32` in single precision.  
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `m` (the parameter, no unit): a real number from 0 to 1, including both.  
**Result:** A complex number.  
**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

## Theta functions

### theta1
C function `rm_elliptic_theta1`, and `rm_elliptic_theta1_f32` in single precision.  
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).  
**Result:** A complex number.  
**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta2
C function `rm_elliptic_theta2`, and `rm_elliptic_theta2_f32` in single precision.  
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).  
**Result:** A complex number.  
**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta3
C function `rm_elliptic_theta3`, and `rm_elliptic_theta3_f32` in single precision.  
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).  
**Result:** A complex number.  
**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta4
C function `rm_elliptic_theta4`, and `rm_elliptic_theta4_f32` in single precision.  
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.  

**Inputs:** `z` (a complex number, no unit): both parts must be finite. `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).  
**Result:** A complex number.  
**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

## Modular functions

### dedekind_eta
C function `rm_elliptic_dedekind_eta`, and `rm_elliptic_dedekind_eta_f32` in single precision.  
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A complex number.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e4
C function `rm_elliptic_eisenstein_e4`, and `rm_elliptic_eisenstein_e4_f32` in single precision.  
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A complex number.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisenstein_e6
C function `rm_elliptic_eisenstein_e6`, and `rm_elliptic_eisenstein_e6_f32` in single precision.  
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A complex number.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### modular_discriminant
C function `rm_elliptic_modular_discriminant`, and `rm_elliptic_modular_discriminant_f32` in single precision.  
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A complex number.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### klein_j
C function `rm_elliptic_klein_j`, and `rm_elliptic_klein_j_f32` in single precision.  
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A complex number. It is 1728 at `tau` = i.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

## Modular group

### reduce_tau
C function `rm_elliptic_reduce_tau`, and `rm_elliptic_reduce_tau_f32` in single precision.  
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.  

**Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.  
**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.  
**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

### automorphy_factor
C function `rm_elliptic_automorphy_factor`, and `rm_elliptic_automorphy_factor_f32` in single precision.  
**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.  

**Inputs:** `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.  
**Result:** A complex number.  
**It fails when:** It does not return an error.

## Additional functions

### carlson_rf
C function `rm_elliptic_carlson_rf`, and `rm_elliptic_carlson_rf_f32` in single precision.  
**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.  

**Inputs:** `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0. `y` (double, none): Finite and at least 0. `z` (double, none): Finite and at least 0.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rd
C function `rm_elliptic_carlson_rd`, and `rm_elliptic_carlson_rd_f32` in single precision.  
**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.  

**Inputs:** `x` (double, none): Finite and at least 0. `y` (double, none): Finite and at least 0. `z` (double, none): Finite and above 0; x and y cannot both be 0.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rc
C function `rm_elliptic_carlson_rc`, and `rm_elliptic_carlson_rc_f32` in single precision.  
**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.  

**Inputs:** `x` (double, none): Finite and at least 0. `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rj
C function `rm_elliptic_carlson_rj`, and `rm_elliptic_carlson_rj_f32` in single precision.  
**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.  

**Inputs:** `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0. `y` (double, none): Finite and at least 0. `z` (double, none): Finite and at least 0. `p` (double, none): Finite and above 0.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlson_rg
C function `rm_elliptic_carlson_rg`, and `rm_elliptic_carlson_rg_f32` in single precision.  
**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.  

**Inputs:** `x` (double, none): Finite and at least 0. `y` (double, none): Finite and at least 0. `z` (double, none): Finite and at least 0.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipf
C function `rm_elliptic_ellipf`, and `rm_elliptic_ellipf_f32` in single precision.  
**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.  

**Inputs:** `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2. `m` (double, none): Finite and at most 1.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipe_incomplete
C function `rm_elliptic_ellipe_incomplete`, and `rm_elliptic_ellipe_incomplete_f32` in single precision.  
**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.  

**Inputs:** `phi` (double, radians): Finite. `m` (double, none): Finite and at most 1.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi
C function `rm_elliptic_ellippi`, and `rm_elliptic_ellippi_f32` in single precision.  
**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.  

**Inputs:** `n` (double, none): Finite and below 1. `m` (double, none): Finite and below 1.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi_incomplete
C function `rm_elliptic_ellippi_incomplete`, and `rm_elliptic_ellippi_incomplete_f32` in single precision.  
**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.  

**Inputs:** `n` (double, none): Finite and below 1. `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2. `m` (double, none): Finite and at most 1.  
**Result:** The value of the integral. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_sn_cn_dn_any_m
C function `rm_elliptic_jacobi_sn_cn_dn_any_m`, and `rm_elliptic_jacobi_sn_cn_dn_any_m_f32` in single precision.  
**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.  

**Inputs:** `u` (double, none): Finite; its scaled value must also be finite. `m` (double, none): Any finite number.  
**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.  
**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_sn_any_m
C function `rm_elliptic_jacobi_sn_any_m`, and `rm_elliptic_jacobi_sn_any_m_f32` in single precision.  
**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.  

**Inputs:** `u` (double, none): Finite; its scaled value must also be finite. `m` (double, none): Any finite number.  
**Result:** The real Jacobi sn value. No unit.  
**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_cn_any_m
C function `rm_elliptic_jacobi_cn_any_m`, and `rm_elliptic_jacobi_cn_any_m_f32` in single precision.  
**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.  

**Inputs:** `u` (double, none): Finite; its scaled value must also be finite. `m` (double, none): Any finite number.  
**Result:** The real Jacobi cn value. No unit.  
**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_dn_any_m
C function `rm_elliptic_jacobi_dn_any_m`, and `rm_elliptic_jacobi_dn_any_m_f32` in single precision.  
**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.  

**Inputs:** `u` (double, none): Finite; its scaled value must also be finite. `m` (double, none): Any finite number.  
**Result:** The real Jacobi dn value. No unit.  
**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobi_arcsn
C function `rm_elliptic_jacobi_arcsn`, and `rm_elliptic_jacobi_arcsn_f32` in single precision.  
**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.  

**Inputs:** `x` (double, none): Finite, from -1 to 1. `m` (double, none): Finite, from 0 to 1.  
**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arccn
C function `rm_elliptic_jacobi_arccn`, and `rm_elliptic_jacobi_arccn_f32` in single precision.  
**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.  

**Inputs:** `x` (double, none): Finite, from -1 to 1. `m` (double, none): Finite, from 0 to 1.  
**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_arcdn
C function `rm_elliptic_jacobi_arcdn`, and `rm_elliptic_jacobi_arcdn_f32` in single precision.  
**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.  

**Inputs:** `x` (double, none): Finite, from sqrt(1 - m) to 1. `m` (double, none): Finite, above 0 and at most 1.  
**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_epsilon
C function `rm_elliptic_jacobi_epsilon`, and `rm_elliptic_jacobi_epsilon_f32` in single precision.  
**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.  

**Inputs:** `u` (double, none): Finite. `m` (double, none): Finite, from 0 to 1.  
**Result:** The real Jacobi epsilon value. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobi_zeta
C function `rm_elliptic_jacobi_zeta`, and `rm_elliptic_jacobi_zeta_f32` in single precision.  
**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.  

**Inputs:** `u` (double, none): Finite. `m` (double, none): Finite, from 0 to 1.  
**Result:** The real Jacobi zeta value. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### eisenstein_e2
C function `rm_elliptic_eisenstein_e2`, and `rm_elliptic_eisenstein_e2_f32` in single precision.  
**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.  

**Inputs:** `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g2
C function `rm_elliptic_weierstrass_g2`, and `rm_elliptic_weierstrass_g2_f32` in single precision.  
**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.  

**Inputs:** `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_g3
C function `rm_elliptic_weierstrass_g3`, and `rm_elliptic_weierstrass_g3_f32` in single precision.  
**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.  

**Inputs:** `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p
C function `rm_elliptic_weierstrass_p`, and `rm_elliptic_weierstrass_p_f32` in single precision.  
**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b. `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_p_prime
C function `rm_elliptic_weierstrass_p_prime`, and `rm_elliptic_weierstrass_p_prime_f32` in single precision.  
**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b. `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_zeta
C function `rm_elliptic_weierstrass_zeta`, and `rm_elliptic_weierstrass_zeta_f32` in single precision.  
**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b. `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrass_sigma
C function `rm_elliptic_weierstrass_sigma`, and `rm_elliptic_weierstrass_sigma_f32` in single precision.  
**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero. `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta1_prime
C function `rm_elliptic_theta1_prime`, and `rm_elliptic_theta1_prime_f32` in single precision.  
**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite. `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.  
**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta2_prime
C function `rm_elliptic_theta2_prime`, and `rm_elliptic_theta2_prime_f32` in single precision.  
**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite. `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.  
**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta3_prime
C function `rm_elliptic_theta3_prime`, and `rm_elliptic_theta3_prime_f32` in single precision.  
**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite. `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.  
**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta4_prime
C function `rm_elliptic_theta4_prime`, and `rm_elliptic_theta4_prime_f32` in single precision.  
**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite. `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.  
**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta_tau
C function `rm_elliptic_theta_tau`, and `rm_elliptic_theta_tau_f32` in single precision.  
**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.  

**Inputs:** `z` (rm_elliptic_complex, none): Both parts finite. `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.  
**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.  
**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

## Release notes

- Unreleased: first version of the COBOL binding.

## Source

The source folder is https://github.com/ricemath/ricemath-elliptic-modular/tree/main/cobol

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change. The copybook `RMELLIPT-U.cpy` has entries that end in `-U`
(`RM-VALUES-U`, `RM-STD-DEVS-U`, `RM-CORR-U`, `RM-OUT-VALUES-U`, `RM-OUT-NOTES-U` and more). Call
the C function with the ending `_propagate`, for example `rm_elliptic_ellipk_propagate`, with the
arrays BY REFERENCE; read the note field `RM-OUT-NOTE-U` and the text with `rmc_note_text`.
The example `cobol/examples/uncertain.cob` tests the note; `cobol/tests/uncertain_replay.cob`
replays `tests/data/uncertain_reference.tsv`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
