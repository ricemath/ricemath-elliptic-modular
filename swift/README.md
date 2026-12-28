# ellipticmodular, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
The Swift package `RiceMathEllipticModular` calls the C library of this project. You give a function a number. It gives back the value, or it throws an `EllipticError` when the input is not valid.

## Install

The package is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. It is built from the source: there is no package on a package index.

In a copy of this repository, build the C library with cargo:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
```

Then add the `swift/` folder of the copy as a path dependency in the `Package.swift` of your program:

```swift
dependencies: [.package(path: "/path/to/ricemath-elliptic-modular/swift")],
targets: [
    .executableTarget(
        name: "MyProgram",
        dependencies: [.product(name: "RiceMathEllipticModular", package: "swift")]),
],
```

Build and run your program with the folder of the C library on the linker path and on the run path:

```sh
swift build -Xlinker -L/path/to/ricemath-elliptic-modular/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-elliptic-modular/target/release
```

## Quick start

```swift
import RiceMathEllipticModular

print(try ellipk(m: 0.5))
let r = try jacobiSnCnDn(u: 0.5, m: 0.3)
print(r.sn, r.cn, r.dn)
do {
    _ = try ellipk(m: 2.0)
} catch let e as EllipticError {
    print("\(e.kind) \(e.field): \(e.reason)")
}
let k = try ellipk(m: Measured(value: 0.5, stdDev: 0.01))
print(k.value, k.stdDev, k.note)
```

The program prints:

```text
1.8540746773013717
0.4742156227118206 0.8804087364264624 0.9656789647459512
invalidInput m: outside the domain of the function
1.8540746773013717 0.00847213084793979 0
```

The first line is K(0.5), the complete elliptic integral of the first kind at m = 0.5. The last line is a result with a standard deviation: the value, the standard deviation and the note.

## Precision

A function that takes `Double` values works in double precision. A function that takes `Float` values works in single precision and returns the single precision type of the result, for example `ComplexF32`. Complex numbers are the structs `Complex` and `ComplexF32`, with the fields `re` and `im`. Results with more than one value are structs, for example `SnCnDn`. All result structs are `Sendable`.

## Errors

A call that the library rejects throws one type, `EllipticError`. Its field `kind` is an `ErrorKind`: `invalidInput`, `unsupported`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`, `badStdDev`, `badCorrelation` or `unavailable`. Its field `field` is the name of the input that caused the error (for example `m`), `reason` is the reason in words, and `position` is the zero-based place of the input in the call. When the library gives them, `expected`, `found`, `index`, `expectedValue` and `foundValue` have a value. A call that throws gives no result.

## Numbers with a standard deviation

A function that takes `Measured` values (a `value` and a `stdDev`) returns a `MeasuredOut` with the fields `value`, `stdDev` and `note`. A `Float` form takes `MeasuredF32`. Read `note` after each call. A note of 0 means nothing to report. A note of 1 plus 256 times (the input place plus 1) means that the result is valid but one input is near a limit. A note of 2 means that the value and the standard deviation are NaN. The function `noteText(note:)` gives the words of a note. A standard deviation that is negative, infinite or NaN throws `badStdDev`.

The functions with the ending `Propagate` take arrays of values and of standard deviations, and an optional correlation matrix (n by n, row-major). They return `Propagated` with `values`, `stdDevs`, `notes` and, when you ask with `wantGradient: true`, the `gradient`.

## Threads

The library keeps no state. You can call each function from many threads at the same time.

## Units and inputs

- `m` is the parameter m = k squared (no unit). `q` is the nome. `tau` is a point in the upper half plane. An angle `phi` is in radians.
- The column "Inputs" of the table gives the unit of each input, and the column "Result" gives the unit of the result.

<!-- swift-functions:begin -->

## Functions

Each section names the `Double` function. The `Float` function and the function with
`Measured` arguments have the same name and the same line in the table.
A call with arrays has the ending `Propagate`; it takes the array form of the C library.

| Function | Inputs (with units) | Result (with unit) |
| --- | --- | --- |
| `ellipk` | `m` (the parameter, no unit) | A real number greater than 0 |
| `ellipe` | `m` (the parameter, no unit) | A real number |
| `nome` | `m` (the parameter, no unit) | A real number `q` from 0 to 1 |
| `parameterFromNome` | `q` (the nome, no unit) | A real number `m` from 0 to 1 |
| `jacobiSn` | `u` (the argument, no unit); `m` (the parameter, no unit) | A real number from -1 to 1 |
| `jacobiCn` | `u` (the argument, no unit); `m` (the parameter, no unit) | A real number from -1 to 1 |
| `jacobiDn` | `u` (the argument, no unit); `m` (the parameter, no unit) | A real number |
| `jacobiAm` | `u` (the argument, no unit); `m` (the parameter, no unit) | A real number, in radians |
| `jacobiSnCnDn` | `u` (the argument, no unit); `m` (the parameter, no unit) | Three real numbers: sn, cn and dn |
| `jacobiSnComplex` | `z` (a complex number, no unit); `m` (the parameter, no unit) | A complex number |
| `jacobiCnComplex` | `z` (a complex number, no unit); `m` (the parameter, no unit) | A complex number |
| `jacobiDnComplex` | `z` (a complex number, no unit); `m` (the parameter, no unit) | A complex number |
| `jacobiSnCnDnComplex` | `z` (a complex number, no unit); `m` (the parameter, no unit) | Three complex numbers: sn, cn and dn |
| `theta1` | `z` (a complex number, no unit); `q` (the nome, no unit) | A complex number |
| `theta2` | `z` (a complex number, no unit); `q` (the nome, no unit) | A complex number |
| `theta3` | `z` (a complex number, no unit); `q` (the nome, no unit) | A complex number |
| `theta4` | `z` (a complex number, no unit); `q` (the nome, no unit) | A complex number |
| `dedekindEta` | `tau` (a complex number, no unit) | A complex number |
| `eisensteinE2` | `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `eisensteinE4` | `tau` (a complex number, no unit) | A complex number |
| `eisensteinE6` | `tau` (a complex number, no unit) | A complex number |
| `modularDiscriminant` | `tau` (a complex number, no unit) | A complex number |
| `kleinJ` | `tau` (a complex number, no unit) | A complex number |
| `weierstrassG2` | `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `weierstrassG3` | `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `weierstrassP` | `z` (rm_elliptic_complex, none); `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `weierstrassPPrime` | `z` (rm_elliptic_complex, none); `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `reduceTau` | `tau` (a complex number, no unit) | A `Reduced` value |
| `automorphyFactor` | `tau` (a complex number, no unit) | A complex number |
| `carlsonRf` | `x` (double, none); `y` (double, none); `z` (double, none) | The value of the integral |
| `carlsonRd` | `x` (double, none); `y` (double, none); `z` (double, none) | The value of the integral |
| `carlsonRc` | `x` (double, none); `y` (double, none) | The value of the integral |
| `ellipf` | `phi` (double, radians); `m` (double, none) | The value of the integral |
| `ellipeIncomplete` | `phi` (double, radians); `m` (double, none) | The value of the integral |
| `carlsonRj` | `x` (double, none); `y` (double, none); `z` (double, none); `p` (double, none) | The value of the integral |
| `carlsonRg` | `x` (double, none); `y` (double, none); `z` (double, none) | The value of the integral |
| `ellippi` | `n` (double, none); `m` (double, none) | The value of the integral |
| `ellippiIncomplete` | `n` (double, none); `phi` (double, radians); `m` (double, none) | The value of the integral |
| `jacobiSnCnDnAnyM` | `u` (double, none); `m` (double, none) | Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number |
| `jacobiSnAnyM` | `u` (double, none); `m` (double, none) | The real Jacobi sn value |
| `jacobiCnAnyM` | `u` (double, none); `m` (double, none) | The real Jacobi cn value |
| `jacobiDnAnyM` | `u` (double, none); `m` (double, none) | The real Jacobi dn value |
| `jacobiArcsn` | `x` (double, none); `m` (double, none) | The argument u, in [-K, K] |
| `jacobiArccn` | `x` (double, none); `m` (double, none) | The argument u, in [0, 2K] |
| `jacobiArcdn` | `x` (double, none); `m` (double, none) | The argument u, in [0, K] |
| `jacobiEpsilon` | `u` (double, none); `m` (double, none) | The real Jacobi epsilon value |
| `jacobiZeta` | `u` (double, none); `m` (double, none) | The real Jacobi zeta value |
| `theta1Prime` | `z` (rm_elliptic_complex, none); `q` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number |
| `theta2Prime` | `z` (rm_elliptic_complex, none); `q` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number |
| `theta3Prime` | `z` (rm_elliptic_complex, none); `q` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number |
| `theta4Prime` | `z` (rm_elliptic_complex, none); `q` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number |
| `thetaTau` | `z` (rm_elliptic_complex, none); `tau` (rm_elliptic_complex, none) | Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values |
| `weierstrassZeta` | `z` (rm_elliptic_complex, none); `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `weierstrassSigma` | `z` (rm_elliptic_complex, none); `tau` (rm_elliptic_complex, none) | Fields `re` and `im` are the real and imaginary parts, each a real number |
| `curveDiscriminant` | `a`; `b` | See the C page |
| `curveJInvariant` | `a`; `b` | See the C page |
| `curveJInvariantFraction` | `a`; `b` | See the C page |
| `curveIsOnCurve` | `a`; `b`; `p`; `pt` | See the C page |
| `curveNeg` | `a`; `b`; `p`; `pt` | See the C page |
| `curveAdd` | `a`; `b`; `p`; `p1`; `p2` | See the C page |
| `curveDouble` | `a`; `b`; `p`; `pt` | See the C page |
| `curveScalarMul` | `a`; `b`; `p`; `pt`; `k` | See the C page |
| `curvePointCount` | `a`; `b`; `p`; `work`; `workLen` | See the C page |
| `curvePointCountLegendre` | `a`; `b`; `p` | See the C page |
| `curvePointCountBsgs` | `a`; `b`; `p`; `work`; `workLen` | See the C page |
| `frobeniusTrace` | `p`; `count` | See the C page |
| `satoTateAngle` | `aP`; `p` | See the C page |
| `eulerFactor` | `aP`; `p`; `good`; `s` | See the C page |
| `lCoefficients` | `ap`; `bad`; `n`; `out` | See the C page |
| `lSeries` | `coeffs`; `n`; `s` | See the C page |
| `lValueAt1` | `coeffs`; `n`; `conductor`; `rootNumber` | See the C page |
| `ellipkPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `ellipePropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `nomePropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `parameterFromNomePropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiSnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiCnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiDnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiAmPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiSnCnDnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `carlsonRfPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `carlsonRdPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `carlsonRcPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `ellipfPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `ellipeIncompletePropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `carlsonRjPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `carlsonRgPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `ellippiPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `ellippiIncompletePropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiSnCnDnAnyMPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiSnAnyMPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiCnAnyMPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiDnAnyMPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiArcsnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiArccnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiArcdnPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiEpsilonPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |
| `jacobiZetaPropagate` | `value`; `stdDev`; `corr`; `outValue`; `outStdDev`; `outNote` |  |

### ellipk
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

### ellipe
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

### nome
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

### parameterFromNome
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

### jacobiSn
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobiCn
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobiDn
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobiAm
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

### jacobiSnCnDn
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

### jacobiSnComplex
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobiCnComplex
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobiDnComplex
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

### jacobiSnCnDnComplex
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

### theta1
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta2
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta3
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### theta4
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

### dedekindEta
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisensteinE2
**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### eisensteinE4
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### eisensteinE6
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### modularDiscriminant
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### kleinJ
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

### weierstrassG2
**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrassG3
**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrassP
**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrassPPrime
**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### reduceTau
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

### automorphyFactor
**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Inputs:**
- `tau` (a complex number, no unit): the original point that you gave to `reduce_tau`. Both parts must be finite.

**Result:** A complex number.

**It fails when:** It does not return an error.

### carlsonRf
**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlsonRd
**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlsonRc
**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipf
**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellipeIncomplete
**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlsonRj
**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### carlsonRg
**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippi
**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### ellippiIncomplete
**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobiSnCnDnAnyM
**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobiSnAnyM
**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobiCnAnyM
**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobiDnAnyM
**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

### jacobiArcsn
**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobiArccn
**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobiArcdn
**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobiEpsilon
**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### jacobiZeta
**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta1Prime
**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta2Prime
**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta3Prime
**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### theta4Prime
**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### thetaTau
**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrassZeta
**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### weierstrassSigma
**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

### curveDiscriminant
**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b as an exact whole number. A curve is smooth when this number is not 0.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveJInvariant
**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a double. Two curves over the complex numbers are the same shape when their j-invariants are equal.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveJInvariantFraction
**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two exact whole numbers. The denominator is above 0.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveIsOnCurve
**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements. The answer is 1 for yes and 0 for no.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveNeg
**In plain words:** Gives the negative of a point of the curve over the field with p elements. The negative has the same x and the opposite y.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveAdd
**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveDouble
**In plain words:** Gives twice a point of the curve over the field with p elements.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curveScalarMul
**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curvePointCount
**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curvePointCountLegendre
**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### curvePointCountBsgs
**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### frobeniusTrace
**In plain words:** Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### satoTateAngle
**In plain words:** Gives the angle whose cosine is a_p / (2 sqrt(p)), in radians. Over many primes these angles follow the Sato-Tate law.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### eulerFactor
**In plain words:** Gives the local factor of the L-series at the prime p and the real number s. Give good = 1 for a prime of good reduction and 0 for a bad prime.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### lCoefficients
**In plain words:** Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i + 1.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### lSeries
**In plain words:** Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### lValueAt1
**In plain words:** Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).

**Inputs:**
See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

### ellipkPropagate
K(m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### ellipePropagate
E(m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### nomePropagate
The elliptic nome with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### parameterFromNomePropagate
The parameter of a nome with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiSnPropagate
Jacobi sn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiCnPropagate
Jacobi cn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiDnPropagate
Jacobi dn(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiAmPropagate
Jacobi am(u | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiSnCnDnPropagate
Jacobi (sn, cn, dn)(u | m) with standard deviations. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### carlsonRfPropagate
Carlson RF(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### carlsonRdPropagate
Carlson RD(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### carlsonRcPropagate
Carlson RC(x, y) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### ellipfPropagate
F(phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### ellipeIncompletePropagate
E(phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### carlsonRjPropagate
Carlson RJ(x, y, z, p) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### carlsonRgPropagate
Carlson RG(x, y, z) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### ellippiPropagate
Pi(n | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### ellippiIncompletePropagate
Pi(n; phi | m) with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiSnCnDnAnyMPropagate
Jacobi (sn, cn, dn) for every finite m, with standard deviations. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiSnAnyMPropagate
Jacobi sn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiCnAnyMPropagate
Jacobi cn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiDnAnyMPropagate
Jacobi dn for every finite m, with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiArcsnPropagate
Inverse Jacobi sn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiArccnPropagate
Inverse Jacobi cn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiArcdnPropagate
Inverse Jacobi dn with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiEpsilonPropagate
Jacobi epsilon with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

### jacobiZetaPropagate
Jacobi zeta with a standard deviation. _propagate: arrays in and out; corr (n x n, row-major) and out_grad (outputs x inputs, row-major) may be NULL.

<!-- swift-functions:end -->

## Release notes

The first release of the Swift package. It has the functions of the C library for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
