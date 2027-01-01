# ellipticmodular, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
The PHP package `ricemath/elliptic-modular` calls the C library of this repository through the FFI extension of PHP. It needs PHP 8.2 or later, and no other package.
You give the library a number. It gives back the value, or an `EllipticException` when the input is not valid.

## Install

The package is not on Packagist. Copy the `php/` folder of the repository into your project, and build the C library with cargo:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
```

Then use a Composer path repository. In the `composer.json` of your project write:

```json
{
    "repositories": [{ "type": "path", "url": "php" }],
    "require": { "ricemath/elliptic-modular": "*@dev" }
}
```

The extension `ffi` must be on, and `ffi.enable` must be `1` (or `true`) for the command line. Start the program with `php -d ffi.enable=1 program.php`.

For a web server, the default value of `ffi.enable` is `preload`. In this mode the code can use FFI only in a file that the server preloads at start. Choose one of two ways: set `ffi.enable=1` in `php.ini` of the server (this lets all code of the server use FFI), or set `ffi.enable=preload` and name a preload script with `opcache.preload` that loads `vendor/autoload.php`. Set `opcache.preload_user` when the server runs as root.

The package finds the C library in this order:

1. The file named by the environment variable `RICEMATH_ELLIPTIC_MODULAR_LIB`.
2. The folder `php/lib/` of the package.
3. The system search, for the file `libricemath_elliptic_modular_capi.so` (Linux), `libricemath_elliptic_modular_capi.dylib` (macOS) or `ricemath_elliptic_modular_capi.dll` (Windows).

When none works, the call throws an `EllipticException` with the kind `LibraryNotFound`. Its message names each place that the package tried.

## Example

This program calls three functions. It shows a result, an error and a result with a standard deviation.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\EllipticModular\Elliptic;
use RiceMath\EllipticModular\EllipticException;
use RiceMath\EllipticModular\Measured;

var_dump(Elliptic::ellipk(0.0));

try {
    Elliptic::ellipk(2.0);
} catch (EllipticException $e) {
    echo $e->kind->name, ' at ', $e->field, "\n";
}

$k = Elliptic::ellipkU(new Measured(0.5, 0.01));
printf("%.6f %.6f %d\n", $k->value, $k->stdDev, $k->note);
```

The program prints:

```text
float(1.5707963267948966)
InvalidInput at m
1.854075 0.008472 0
```

## Precision

A method with the plain name works in double precision. The method with the ending `F32` works in single precision. Its types have the ending `F32` too, for example `ComplexF32`. PHP numbers are double precision: a single precision call rounds each input to `float`.
Complex numbers are the classes `Complex` and `ComplexF32`, with the properties `re` and `im`. Results are `readonly` objects.

## Errors

A call that the library rejects throws an `EllipticException`. Read these properties:

- `kind`: an `ErrorKind` such as `InvalidInput`, `Unsupported`, `NoValue` or `NoConvergence`.
- `status`: the status code of the C library.
- `position`: the zero-based position of the input that caused the error, or `null`.
- `field`: the name of that input, and `reason`: the text of the reason.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: numbers that the library gives for some errors, or `null`.

`ErrorKind::fromCode($code)` gives the kind of a status code. A list that is too short is an `InvalidInput` error with the name of the list in `field`.

## Numbers with an uncertainty

A method with the ending `U` takes `Measured` numbers (`value` and `stdDev`) and gives a `MeasuredOut` (`value`, `stdDev` and `note`). Read `note` after each call: `0` means nothing to report. A note is `kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: the result is valid, but near a limit of the method. Kind 2 is `unavailable`: `value` and `stdDev` are `NAN`. The method `noteText($note)` gives the text of a note. The method with the ending `Propagate` takes lists and gives an array with the keys `value`, `stdDev`, `note` and `gradient`. A `stdDev` that is negative or not finite is an ``BadStdDev` error.

## Units and inputs

- `m` is the parameter m = k squared (no unit). `q` is the nome. `tau` is a point in the upper half plane. An angle `phi` is in radians.
- The valid range of each input is on the function page of the C library, `docs/c-api.md`.
- A 64-bit number that is larger than `PHP_INT_MAX` comes back as a negative `int`: read it as unsigned.

## Functions

Each line has the method of the plain form, the other forms (single precision, `U` with an uncertainty, `Propagate`), the inputs with their units and the result with its unit. A method with a `bulk` or `batch` in its name works on whole lists.

<!-- gen_php:table:begin -->
| Function | Other forms | Inputs | Result |
| --- | --- | --- | --- |
| `Elliptic::ellipk` | `ellipkF32`, `ellipkPropagate`, `ellipkU`, `ellipkF32U` | `m` (no unit) | `float` (no unit) |
| `Elliptic::ellipe` | `ellipeF32`, `ellipePropagate`, `ellipeU`, `ellipeF32U` | `m` (no unit) | `float` (no unit) |
| `Elliptic::nome` | `nomeF32`, `nomePropagate`, `nomeU`, `nomeF32U` | `m` (no unit) | `float` (no unit) |
| `Elliptic::parameterFromNome` | `parameterFromNomeF32`, `parameterFromNomePropagate`, `parameterFromNomeU`, `parameterFromNomeF32U` | `q` (no unit) | `float` (no unit) |
| `Elliptic::jacobiSn` | `jacobiSnF32`, `jacobiSnPropagate`, `jacobiSnU`, `jacobiSnF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiCn` | `jacobiCnF32`, `jacobiCnPropagate`, `jacobiCnU`, `jacobiCnF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiDn` | `jacobiDnF32`, `jacobiDnPropagate`, `jacobiDnU`, `jacobiDnF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiAm` | `jacobiAmF32`, `jacobiAmPropagate`, `jacobiAmU`, `jacobiAmF32U` | `u` (no unit), `m` (no unit) | `float` (radian) |
| `Elliptic::jacobiSnCnDn` | `jacobiSnCnDnF32`, `jacobiSnCnDnPropagate`, `jacobiSnCnDnU`, `jacobiSnCnDnF32U` | `u` (no unit), `m` (no unit) | `SnCnDn` (no unit) |
| `Elliptic::jacobiSnComplex` | `jacobiSnComplexF32` | `z` (`Complex`, no unit), `m` (no unit) | `Complex` (no unit) |
| `Elliptic::jacobiCnComplex` | `jacobiCnComplexF32` | `z` (`Complex`, no unit), `m` (no unit) | `Complex` (no unit) |
| `Elliptic::jacobiDnComplex` | `jacobiDnComplexF32` | `z` (`Complex`, no unit), `m` (no unit) | `Complex` (no unit) |
| `Elliptic::jacobiSnCnDnComplex` | `jacobiSnCnDnComplexF32` | `z` (`Complex`, no unit), `m` (no unit) | `SnCnDnComplex` (no unit) |
| `Elliptic::theta1` | `theta1F32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta2` | `theta2F32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta3` | `theta3F32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta4` | `theta4F32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::dedekindEta` | `dedekindEtaF32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::eisensteinE2` | `eisensteinE2F32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::eisensteinE4` | `eisensteinE4F32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::eisensteinE6` | `eisensteinE6F32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::modularDiscriminant` | `modularDiscriminantF32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::kleinJ` | `kleinJF32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::weierstrassG2` | `weierstrassG2F32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::weierstrassG3` | `weierstrassG3F32` | `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::weierstrassP` | `weierstrassPF32` | `z` (`Complex`, no unit), `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::weierstrassPPrime` | `weierstrassPPrimeF32` | `z` (`Complex`, no unit), `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::reduceTau` | `reduceTauF32` | `tau` (`Complex`, no unit) | `Reduced` (no unit) |
| `Elliptic::automorphyFactor` | `automorphyFactorF32` | `r` (`Reduced`, no unit), `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::carlsonRf` | `carlsonRfF32`, `carlsonRfPropagate`, `carlsonRfU`, `carlsonRfF32U` | `x` (no unit), `y` (no unit), `z` (no unit) | `float` (no unit) |
| `Elliptic::carlsonRd` | `carlsonRdF32`, `carlsonRdPropagate`, `carlsonRdU`, `carlsonRdF32U` | `x` (no unit), `y` (no unit), `z` (no unit) | `float` (no unit) |
| `Elliptic::carlsonRc` | `carlsonRcF32`, `carlsonRcPropagate`, `carlsonRcU`, `carlsonRcF32U` | `x` (no unit), `y` (no unit) | `float` (no unit) |
| `Elliptic::ellipf` | `ellipfF32`, `ellipfPropagate`, `ellipfU`, `ellipfF32U` | `phi` (radian), `m` (no unit) | `float` (no unit) |
| `Elliptic::ellipeIncomplete` | `ellipeIncompleteF32`, `ellipeIncompletePropagate`, `ellipeIncompleteU`, `ellipeIncompleteF32U` | `phi` (radian), `m` (no unit) | `float` (no unit) |
| `Elliptic::carlsonRj` | `carlsonRjF32`, `carlsonRjPropagate`, `carlsonRjU`, `carlsonRjF32U` | `x` (no unit), `y` (no unit), `z` (no unit), `p` (no unit) | `float` (no unit) |
| `Elliptic::carlsonRg` | `carlsonRgF32`, `carlsonRgPropagate`, `carlsonRgU`, `carlsonRgF32U` | `x` (no unit), `y` (no unit), `z` (no unit) | `float` (no unit) |
| `Elliptic::ellippi` | `ellippiF32`, `ellippiPropagate`, `ellippiU`, `ellippiF32U` | `n` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::ellippiIncomplete` | `ellippiIncompleteF32`, `ellippiIncompletePropagate`, `ellippiIncompleteU`, `ellippiIncompleteF32U` | `n` (no unit), `phi` (radian), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiSnCnDnAnyM` | `jacobiSnCnDnAnyMF32`, `jacobiSnCnDnAnyMPropagate`, `jacobiSnCnDnAnyMU`, `jacobiSnCnDnAnyMF32U` | `u` (no unit), `m` (no unit) | `SnCnDn` (no unit) |
| `Elliptic::jacobiSnAnyM` | `jacobiSnAnyMF32`, `jacobiSnAnyMPropagate`, `jacobiSnAnyMU`, `jacobiSnAnyMF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiCnAnyM` | `jacobiCnAnyMF32`, `jacobiCnAnyMPropagate`, `jacobiCnAnyMU`, `jacobiCnAnyMF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiDnAnyM` | `jacobiDnAnyMF32`, `jacobiDnAnyMPropagate`, `jacobiDnAnyMU`, `jacobiDnAnyMF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiArcsn` | `jacobiArcsnF32`, `jacobiArcsnPropagate`, `jacobiArcsnU`, `jacobiArcsnF32U` | `x` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiArccn` | `jacobiArccnF32`, `jacobiArccnPropagate`, `jacobiArccnU`, `jacobiArccnF32U` | `x` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiArcdn` | `jacobiArcdnF32`, `jacobiArcdnPropagate`, `jacobiArcdnU`, `jacobiArcdnF32U` | `x` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiEpsilon` | `jacobiEpsilonF32`, `jacobiEpsilonPropagate`, `jacobiEpsilonU`, `jacobiEpsilonF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::jacobiZeta` | `jacobiZetaF32`, `jacobiZetaPropagate`, `jacobiZetaU`, `jacobiZetaF32U` | `u` (no unit), `m` (no unit) | `float` (no unit) |
| `Elliptic::theta1Prime` | `theta1PrimeF32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta2Prime` | `theta2PrimeF32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta3Prime` | `theta3PrimeF32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::theta4Prime` | `theta4PrimeF32` | `z` (`Complex`, no unit), `q` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::thetaTau` | `thetaTauF32` | `z` (`Complex`, no unit), `tau` (`Complex`, no unit) | `Theta` (no unit) |
| `Elliptic::weierstrassZeta` | `weierstrassZetaF32` | `z` (`Complex`, no unit), `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::weierstrassSigma` | `weierstrassSigmaF32` | `z` (`Complex`, no unit), `tau` (`Complex`, no unit) | `Complex` (no unit) |
| `Elliptic::curveDiscriminant` | none | `a` (no unit), `b` (no unit) | `I128` (no unit) |
| `Elliptic::curveJInvariant` | none | `a` (no unit), `b` (no unit) | `float` (no unit) |
| `Elliptic::curveJInvariantFraction` | none | `a` (no unit), `b` (no unit) | `Fraction` (no unit) |
| `Elliptic::curveIsOnCurve` | none | `a` (no unit), `b` (no unit), `p` (no unit), `pt` (`Point`, no unit) | `int` (no unit) |
| `Elliptic::curveNeg` | none | `a` (no unit), `b` (no unit), `p` (no unit), `pt` (`Point`, no unit) | `Point` (no unit) |
| `Elliptic::curveAdd` | none | `a` (no unit), `b` (no unit), `p` (no unit), `p1` (`Point`, no unit), `p2` (`Point`, no unit) | `Point` (no unit) |
| `Elliptic::curveDouble` | none | `a` (no unit), `b` (no unit), `p` (no unit), `pt` (`Point`, no unit) | `Point` (no unit) |
| `Elliptic::curveScalarMul` | none | `a` (no unit), `b` (no unit), `p` (no unit), `pt` (`Point`, no unit), `k` (no unit) | `Point` (no unit) |
| `Elliptic::curvePointCount` | none | `a` (no unit), `b` (no unit), `p` (no unit) | `int` (no unit) |
| `Elliptic::curvePointCountLegendre` | none | `a` (no unit), `b` (no unit), `p` (no unit) | `int` (no unit) |
| `Elliptic::curvePointCountBsgs` | none | `a` (no unit), `b` (no unit), `p` (no unit) | `int` (no unit) |
| `Elliptic::frobeniusTrace` | none | `p` (no unit), `count` (no unit) | `int` (no unit) |
| `Elliptic::satoTateAngle` | none | `aP` (no unit), `p` (no unit) | `float` (radian) |
| `Elliptic::eulerFactor` | none | `aP` (no unit), `p` (no unit), `good` (no unit), `s` (no unit) | `float` (no unit) |
| `Elliptic::curvePointCountWorkLen` | none | `p` (no unit) | `int` (no unit) |
| `Elliptic::curveIsPrime` | none | `n` (no unit) | `int` (no unit) |
| `Elliptic::lCoefficients` | none | `ap` (list of numbers, no unit), `bad` (list of numbers, no unit) | `array` (no unit) |
| `Elliptic::lSeries` | none | `coeffs` (list of numbers, no unit), `s` (no unit) | `LValue` (no unit) |
| `Elliptic::lValueAt1` | none | `coeffs` (list of numbers, no unit), `conductor` (no unit), `rootNumber` (no unit) | `LValue` (no unit) |
| `Elliptic::thetaQMax` | none | none | `float` (no unit) |
| `Elliptic::reduceMaxSteps` | none | none | `int` (no unit) |
| `Elliptic::errorKind` | none | `code` (no unit) | `int` (no unit) |
| `Elliptic::errorKindName` | none | `code` (no unit) | `string` (no unit) |
| `Elliptic::version` | none | none | `string` (no unit) |
| `Elliptic::ellipkBatch` | none | `input` (list of numbers, no unit), `len` (no unit), `firstError` (list of numbers, no unit) | `array` (no unit) |
| `Elliptic::ellipeBatch` | none | `input` (list of numbers, no unit), `len` (no unit), `firstError` (list of numbers, no unit) | `array` (no unit) |
| `Elliptic::nomeBatch` | none | `input` (list of numbers, no unit), `len` (no unit), `firstError` (list of numbers, no unit) | `array` (no unit) |
| `Elliptic::parameterFromNomeBatch` | none | `input` (list of numbers, no unit), `len` (no unit), `firstError` (list of numbers, no unit) | `array` (no unit) |
| `Elliptic::noteText` | none | `note` (no unit) | `string` (no unit) |
<!-- gen_php:table:end -->

## Function details

<!-- gen_php:sections:begin -->
### ellipk

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

**In PHP:** `Elliptic::ellipk(float $m): float`

### ellipe

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

**In PHP:** `Elliptic::ellipe(float $m): float`

### nome

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

**In PHP:** `Elliptic::nome(float $m): float`

### parameter_from_nome

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

**In PHP:** `Elliptic::parameterFromNome(float $q): float`

### jacobi_sn

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**In PHP:** `Elliptic::jacobiSn(float $u, float $m): float`

### jacobi_cn

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**In PHP:** `Elliptic::jacobiCn(float $u, float $m): float`

### jacobi_dn

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

**In PHP:** `Elliptic::jacobiDn(float $u, float $m): float`

### jacobi_am

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

**In PHP:** `Elliptic::jacobiAm(float $u, float $m): float`

### jacobi_sn_cn_dn

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

**In PHP:** `Elliptic::jacobiSnCnDn(float $u, float $m): SnCnDn`

### jacobi_sn_complex

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes sn from the joined complex values.

**In PHP:** `Elliptic::jacobiSnComplex(Complex $z, float $m): Complex`

### jacobi_cn_complex

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes cn from the joined complex values.

**In PHP:** `Elliptic::jacobiCnComplex(Complex $z, float $m): Complex`

### jacobi_dn_complex

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes dn from the joined complex values.

**In PHP:** `Elliptic::jacobiDnComplex(Complex $z, float $m): Complex`

### jacobi_sn_cn_dn_complex

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

**In PHP:** `Elliptic::jacobiSnCnDnComplex(Complex $z, float $m): SnCnDnComplex`

### theta1

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**In PHP:** `Elliptic::theta1(Complex $z, Complex $q): Complex`

### theta2

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**In PHP:** `Elliptic::theta2(Complex $z, Complex $q): Complex`

### theta3

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**In PHP:** `Elliptic::theta3(Complex $z, Complex $q): Complex`

### theta4

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

**In PHP:** `Elliptic::theta4(Complex $z, Complex $q): Complex`

### dedekind_eta

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

**In PHP:** `Elliptic::dedekindEta(Complex $tau): Complex`

### eisenstein_e2

**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces tau and sums the E2 series with its modular correction.

**In PHP:** `Elliptic::eisensteinE2(Complex $tau): Complex`

### eisenstein_e4

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

**In PHP:** `Elliptic::eisensteinE4(Complex $tau): Complex`

### eisenstein_e6

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

**In PHP:** `Elliptic::eisensteinE6(Complex $tau): Complex`

### modular_discriminant

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

**In PHP:** `Elliptic::modularDiscriminant(Complex $tau): Complex`

### klein_j

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

**In PHP:** `Elliptic::kleinJ(Complex $tau): Complex`

### weierstrass_g2

**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E4.

**In PHP:** `Elliptic::weierstrassG2(Complex $tau): Complex`

### weierstrass_g3

**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E6.

**In PHP:** `Elliptic::weierstrassG3(Complex $tau): Complex`

### weierstrass_p

**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

**In PHP:** `Elliptic::weierstrassP(Complex $z, Complex $tau): Complex`

### weierstrass_p_prime

**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

**In PHP:** `Elliptic::weierstrassPPrime(Complex $z, Complex $tau): Complex`

### reduce_tau

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

**In PHP:** `Elliptic::reduceTau(Complex $tau): Reduced`

### carlson_rf

**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**In PHP:** `Elliptic::carlsonRf(float $x, float $y, float $z): float`

### carlson_rd

**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**In PHP:** `Elliptic::carlsonRd(float $x, float $y, float $z): float`

### carlson_rc

**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**In PHP:** `Elliptic::carlsonRc(float $x, float $y): float`

### ellipf

**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**In PHP:** `Elliptic::ellipf(float $phi, float $m): float`

### ellipe_incomplete

**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**In PHP:** `Elliptic::ellipeIncomplete(float $phi, float $m): float`

### carlson_rj

**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

**In PHP:** `Elliptic::carlsonRj(float $x, float $y, float $z, float $p): float`

### carlson_rg

**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It combines RF and RD, with separate formulas at zero arguments.

**In PHP:** `Elliptic::carlsonRg(float $x, float $y, float $z): float`

### ellippi

**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**In PHP:** `Elliptic::ellippi(float $n, float $m): float`

### ellippi_incomplete

**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

**In PHP:** `Elliptic::ellippiIncomplete(float $n, float $phi, float $m): float`

### jacobi_sn_cn_dn_any_m

**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**In PHP:** `Elliptic::jacobiSnCnDnAnyM(float $u, float $m): SnCnDn`

### jacobi_sn_any_m

**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**In PHP:** `Elliptic::jacobiSnAnyM(float $u, float $m): float`

### jacobi_cn_any_m

**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**In PHP:** `Elliptic::jacobiCnAnyM(float $u, float $m): float`

### jacobi_dn_any_m

**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

**In PHP:** `Elliptic::jacobiDnAnyM(float $u, float $m): float`

### jacobi_arcsn

**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**In PHP:** `Elliptic::jacobiArcsn(float $x, float $m): float`

### jacobi_arccn

**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**In PHP:** `Elliptic::jacobiArccn(float $x, float $m): float`

### jacobi_arcdn

**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

**In PHP:** `Elliptic::jacobiArcdn(float $x, float $m): float`

### jacobi_epsilon

**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m).

**In PHP:** `Elliptic::jacobiEpsilon(float $u, float $m): float`

### jacobi_zeta

**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m) and subtracts u E(m)/K(m), with a zero ratio at m = 1.

**In PHP:** `Elliptic::jacobiZeta(float $u, float $m): float`

### theta1_prime

**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**In PHP:** `Elliptic::theta1Prime(Complex $z, Complex $q): Complex`

### theta2_prime

**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**In PHP:** `Elliptic::theta2Prime(Complex $z, Complex $q): Complex`

### theta3_prime

**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**In PHP:** `Elliptic::theta3Prime(Complex $z, Complex $q): Complex`

### theta4_prime

**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

**In PHP:** `Elliptic::theta4Prime(Complex $z, Complex $q): Complex`

### theta_tau

**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It transforms tau and sums the theta series with the continuous root exp(i*pi*tau/4).

**In PHP:** `Elliptic::thetaTau(Complex $z, Complex $tau): Theta`

### weierstrass_zeta

**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

**In PHP:** `Elliptic::weierstrassZeta(Complex $z, Complex $tau): Complex`

### weierstrass_sigma

**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

**In PHP:** `Elliptic::weierstrassSigma(Complex $z, Complex $tau): Complex`

### curve_discriminant

**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b as an exact whole number. A curve is smooth when this number is not 0.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveDiscriminant(int $a, int $b): I128`

### curve_j_invariant

**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a double. Two curves over the complex numbers are the same shape when their j-invariants are equal.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveJInvariant(int $a, int $b): float`

### curve_j_invariant_fraction

**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two exact whole numbers. The denominator is above 0.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveJInvariantFraction(int $a, int $b): Fraction`

### curve_is_on_curve

**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements. The answer is 1 for yes and 0 for no.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveIsOnCurve(int $a, int $b, int $p, Point $pt): int`

### curve_neg

**In plain words:** Gives the negative of a point of the curve over the field with p elements. The negative has the same x and the opposite y.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveNeg(int $a, int $b, int $p, Point $pt): Point`

### curve_add

**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveAdd(int $a, int $b, int $p, Point $p1, Point $p2): Point`

### curve_double

**In plain words:** Gives twice a point of the curve over the field with p elements.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveDouble(int $a, int $b, int $p, Point $pt): Point`

### curve_scalar_mul

**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveScalarMul(int $a, int $b, int $p, Point $pt, int $k): Point`

### curve_point_count

**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curvePointCount(int $a, int $b, int $p): int`

### curve_point_count_legendre

**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curvePointCountLegendre(int $a, int $b, int $p): int`

### curve_point_count_bsgs

**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curvePointCountBsgs(int $a, int $b, int $p): int`

### frobenius_trace

**In plain words:** Gives the trace a_p = p + 1 - count. You need it as the input of the angle, the Euler factor and the L-series. The trace is always between -2 sqrt p and 2 sqrt p.

**Inputs:**
- `p` (no unit): a prime, 2 <= p < 2^62.
- `count` (no unit): the number of points with infinity.

**Result:** The trace as an `i64`.

**It fails when:** p is out of range or the trace is outside the Hasse bound.

**Method:** One subtraction in 128-bit numbers and a bound check.

**In PHP:** `Elliptic::frobeniusTrace(int $p, int $count): int`

### sato_tate_angle

**In plain words:** Gives the angle theta with cos(theta) = a_p / (2 sqrt p), in radians. You need it for a Sato-Tate histogram. The angle is between 0 and pi.

**Inputs:**
- `a_p` (no unit): the trace.
- `p` (no unit): the prime.

**Result:** A real number in radians, from 0 to pi.

**It fails when:** p is below 2, or a_p is outside the Hasse bound.

**Method:** Arc cosine through `libm`.

**In PHP:** `Elliptic::satoTateAngle(int $aP, int $p): float`

### euler_factor

**In plain words:** Gives the local factor 1 / (1 - a_p p^-s + p^(1-2s)) of the L-series at one prime. You need it to build an Euler product. At a bad prime the last term is left out.

**Inputs:**
- `a_p`, `p` (no unit): the trace and the prime.
- `good` (flag): false at a bad prime.
- `s` (no unit): a finite real number.

**Result:** A real number.

**It fails when:** p is below 2, s is not finite, a_p breaks the Hasse bound at a good prime, or the denominator is 0.

**Method:** Exponentials and logarithms through `libm`.

**In PHP:** `Elliptic::eulerFactor(int $aP, int $p, int $good, float $s): float`

### curve_point_count_work_len

**In plain words:** Gives the number of 64-bit values of work memory that the point count needs for the prime p. You give that memory to the count.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curvePointCountWorkLen(int $p): int`

### curve_is_prime

**In plain words:** Tells if a whole number is prime. The answer is 1 for yes and 0 for no.

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

**In PHP:** `Elliptic::curveIsPrime(int $n): int`

### l_coefficients

**In plain words:** Builds the coefficients a_1 to a_M of the L-series from the traces that you give. You need them for a sum of the series. At a bad prime the second part of the rule is left out.

**Inputs:**
- `ap` (whole numbers): index i holds the trace at the prime i + 1.
- `bad` (flags): index i is true at a bad prime.
- `out` (whole numbers): the result slice; its length is M.

**Result:** `out` holds a_1 to a_M.

**It fails when:** `ap` or `bad` is shorter than `out`, a trace breaks its bound, or a value does not fit in `i64`.

**Method:** The smallest prime factor of each n, and the two rules above.

**In PHP:** `Elliptic::lCoefficients(array $ap, array $bad): array`

### l_series

**In plain words:** Sums the first M terms of the L-series at a real number s above 3/2. You need it to check an Euler product. It also gives a bound of the terms that are left out.

**Inputs:**
- `coeffs` (whole numbers): a_1 to a_M.
- `s` (no unit): a real number above 3/2.

**Result:** `LValue { value, tail_bound }`.

**It fails when:** `coeffs` is empty or s is not above 3/2.

**Method:** A direct sum with `libm`.

**In PHP:** `Elliptic::lSeries(array $coeffs, float $s): LValue`

### l_value_at_1

**In plain words:** Gives L(E, 1) from the coefficients, the conductor N and the root number w. You need it to test the Birch and Swinnerton-Dyer values. If w is -1 the value is 0.

**Inputs:**
- `coeffs` (whole numbers): a_1 to a_M.
- `conductor` (no unit): N, from 1 to 2^53.
- `root_number` (no unit): 1 or -1.

**Result:** `LValue { value, tail_bound }`.

**It fails when:** `coeffs` is empty, N is out of range, or w is not 1 or -1.

**Method:** A direct sum with `libm`.

**In PHP:** `Elliptic::lValueAt1(array $coeffs, int $conductor, int $rootNumber): LValue`

### ellipk_batch

**In plain words:** Fill a table with the values of `ellipk`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**In PHP:** `Elliptic::ellipkBatch(array $input, int $len, array $firstError): array`

### ellipe_batch

**In plain words:** Fill a table with the values of `ellipe`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**In PHP:** `Elliptic::ellipeBatch(array $input, int $len, array $firstError): array`

### nome_batch

**In plain words:** Fill a table with the values of `nome`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**In PHP:** `Elliptic::nomeBatch(array $input, int $len, array $firstError): array`

### parameter_from_nome_batch

**In plain words:** Fill a table with the values of `parameter_from_nome`, one value for each input row.

**Inputs:** Equally sized input and writable output tables of doubles.

**Result:** Scalar values in input order, with NaN at failed rows.

**It fails when:** Lengths differ, or a scalar call fails. The first failing row is reported.

**Method:** Call the scalar function once for each row.

**In PHP:** `Elliptic::parameterFromNomeBatch(array $input, int $len, array $firstError): array`
<!-- gen_php:sections:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
