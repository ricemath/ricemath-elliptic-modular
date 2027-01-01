
# ellipticmodular, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
The Java package `com.ricemath.ellipticmodular` calls the C library of this repository through the Foreign Function and Memory API.
You give the library a number. It gives back the value, or an `EllipticException` when the input is not valid.

## Install

Java 25 or later is needed. Install version 0.1.2 with Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-elliptic-modular</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle:

```groovy
implementation 'com.ricemath:ricemath-elliptic-modular:0.1.2'
```

If the registry does not have this version, build it from the source. In a copy of this repository, run:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/ellipticmodular/*.java
jar --create --file target/java/ricemath-elliptic-modular.jar -C target/java/classes .
```

Put the jar on the class path of your program. Start the JVM with the system property `ricemath.elliptic-modular.lib` set to the C library that `cargo build` made in `target/release/`:

```sh
java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath-elliptic-modular.jar:. \
  -Dricemath.elliptic-modular.lib=<path of the copy>/target/release/libricemath_elliptic_modular_capi.so Example
```

The jar will hold the C library for each platform: Linux x86_64, Linux aarch64, macOS x86_64, macOS aarch64 and Windows x86_64. On another platform the loader throws an error that names the platform and the property `ricemath.elliptic-modular.lib`. Set that property to a C library that you built to use it there.

The loader copies the library from `native/<os>-<arch>/` in the jar to a private temporary folder of the process, loads it, and removes it when the process ends.

The package finds the C library in this order: the system property `ricemath.elliptic-modular.lib`, the environment variable `RICEMATH_ELLIPTIC_MODULAR_LIB`, the library for the platform in the jar, then the system library path. If an attempt fails, the loader tries the next location. Start the JVM with `--enable-native-access=ALL-UNNAMED`.

## Quick start

```java
import com.ricemath.ellipticmodular.Elliptic;

public final class Example {
    public static void main(String[] args) {
        System.out.println(Elliptic.ellipk(0.0));
    }
}
```

This prints `1.5707963267948966`, which is pi / 2.

## Precision

A method that takes `double` values works in double precision. A method that takes `float` values works in single precision and returns the `F32` type of the result. A call with an `int` literal picks the single precision form: write `1.0` for double precision.
Complex numbers are the types `Complex` and `ComplexF32`. Their parts are in radians where an angle is meant, and in plain numbers otherwise.

The following C forms are not in this Java package. Existing single precision methods remain checked against the C header.

| C function ending or name | reason |
| --- | --- |
| `*_ratio` | the forms of this language come with its own task |
| `*_i64` | the forms of this language come with its own task |
| `euler_factor_f32` | the forms of this language come with its own task |
| `sato_tate_angle_f32` | the forms of this language come with its own task |

## Errors

A call that the library rejects throws `EllipticException`. Its `kind()` gives an `ErrorKind`. The methods `errorKind` and `errorKindName` give the kind of a status code as an `ErrorKind` and as its name, as the C library has `error_kind` and `error_kind_name`.

## Units and inputs

- `m` is the parameter m = k squared (no unit). `q` is the nome. `tau` is a point in the upper half plane. An angle `phi` is in radians.
- The valid range of each input is in the Javadoc of the method and on the function page of the C library, `docs/c-api.md`.

## Functions

Each section names the double precision method. The single precision method has the same name and `float` arguments.

### thetaQMax
The largest modulus of the nome q that the theta functions accept (a plain number).
### reduceMaxSteps
The step limit of `reduceTau`, as a count.
### version
The version text of the C library.
### errorKind
The kind of a status code, as an `ErrorKind` (the low byte of the code).
### errorKindName
The name of the kind of a status code, for example `no_value`; an unknown code gives `unknown`.
### ellipk
The complete elliptic integral K(m).
### ellipe
The complete elliptic integral E(m).
### nome
The nome q of the parameter m.
### parameterFromNome
The parameter m of the nome q.
### jacobiSn
The Jacobi function sn(u, m).
### jacobiCn
The Jacobi function cn(u, m).
### jacobiDn
The Jacobi function dn(u, m).
### jacobiAm
The Jacobi amplitude am(u, m), in radians.
### jacobiSnCnDn
The three Jacobi functions sn, cn and dn in one call.
### jacobiSnComplex
The function sn for a complex argument.
### jacobiCnComplex
The function cn for a complex argument.
### jacobiDnComplex
The function dn for a complex argument.
### jacobiSnCnDnComplex
The three Jacobi functions for a complex argument in one call.
### theta1
The theta function 1 of z and the nome q.
### theta2
The theta function 2 of z and the nome q.
### theta3
The theta function 3 of z and the nome q.
### theta4
The theta function 4 of z and the nome q.
### dedekindEta
The Dedekind eta function of tau.
### eisensteinE2
The Eisenstein series E2 of tau.
### eisensteinE4
The Eisenstein series E4 of tau.
### eisensteinE6
The Eisenstein series E6 of tau.
### modularDiscriminant
The modular discriminant of tau.
### kleinJ
The Klein invariant j of tau.
### weierstrassG2
The Weierstrass invariant g2 of tau.
### weierstrassG3
The Weierstrass invariant g3 of tau.
### weierstrassP
The Weierstrass function P(z, tau).
### weierstrassPPrime
The derivative of the Weierstrass function P(z, tau).
### reduceTau
Moves tau into the fundamental domain and gives the matrix of the move.
### automorphyFactor
The factor of a reduction for tau.
### carlsonRf
The Carlson integral RF(x, y, z).
### carlsonRd
The Carlson integral RD(x, y, z).
### carlsonRc
The Carlson integral RC(x, y).
### ellipf
The incomplete elliptic integral of the first kind F(phi, m); phi in radians.
### ellipeIncomplete
The incomplete elliptic integral of the second kind E(phi, m); phi in radians.
### carlsonRj
The Carlson integral RJ(x, y, z, p).
### carlsonRg
The Carlson integral RG(x, y, z).
### ellippi
The complete elliptic integral of the third kind Pi(n, m).
### ellippiIncomplete
The incomplete elliptic integral of the third kind Pi(n, phi, m); phi in radians.
### jacobiSnCnDnAnyM
The three Jacobi functions for any real m.
### jacobiSnAnyM
The function sn for any real m.
### jacobiCnAnyM
The function cn for any real m.
### jacobiDnAnyM
The function dn for any real m.
### jacobiArcsn
The inverse of sn.
### jacobiArccn
The inverse of cn.
### jacobiArcdn
The inverse of dn.
### jacobiEpsilon
The Jacobi epsilon function.
### jacobiZeta
The Jacobi zeta function.
### theta1Prime
The derivative of theta 1 with respect to z.
### theta2Prime
The derivative of theta 2 with respect to z.
### theta3Prime
The derivative of theta 3 with respect to z.
### theta4Prime
The derivative of theta 4 with respect to z.
### thetaTau
The four theta functions of z and tau in one call.
### weierstrassZeta
The Weierstrass zeta function of z and tau.
### weierstrassSigma
The Weierstrass sigma function of z and tau.
### curveDiscriminant
The exact discriminant of y^2 = x^3 + a x + b, as a BigInteger.
### curveJInvariant
The j-invariant of the curve as a double.
### curveJInvariantFraction
The j-invariant of the curve as a reduced Fraction.
### curveIsOnCurve
True when a point is on the curve over F_p.
### curveNeg
The negative of a point.
### curveAdd
The sum of two points.
### curveDouble
Twice a point.
### curveScalarMul
The point k P.
### curvePointCount
The number of points over F_p.
### curvePointCountLegendre
The number of points over F_p by the Legendre sum.
### curvePointCountBsgs
The number of points over F_p by baby and giant steps.
### curvePointCountWorkLen
The number of work values that the point count needs.
### curveIsPrime
True when n is prime.
### frobeniusTrace
The Frobenius trace p + 1 - count.
### satoTateAngle
The Sato-Tate angle acos(a_p / (2 sqrt p)), in radians.
### eulerFactor
The Euler factor at s for a prime with trace a_p.
### lCoefficients
The L-series coefficients a(1) to a(n) from the traces.
### lSeries
The L-series sum at s with a bound of the rest, as an LValue.
### lValueAt1
The L-series value at 1 from the conductor and the root number, as an LValue.

The curve functions have no single precision form: the C library has none. Points are `CurvePoint` records; a uint64 argument is a Java `long` read as unsigned.

## Batch calls

The scalar methods remain available for each table row. These C buffer calls
have no Java method yet:

| Method | Reason |
| --- | --- |
| `ellipeBatch` | the other languages get the batch calls with a later task |
| `ellipkBatch` | the other languages get the batch calls with a later task |
| `nomeBatch` | the other languages get the batch calls with a later task |
| `parameterFromNomeBatch` | the other languages get the batch calls with a later task |

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change. A call with `double` or `float` arguments gives the same type, the same bits and the same errors as before.

To add an uncertainty, wrap each input in `Measured(value, stdDev)`, in the order of the plain method. Use `Measured.exact(x)` for an exact input. The call has the same name and gives a `MeasuredResult` (the methods `jacobiSnCnDn` and `jacobiSnCnDnAnyM` give a `SnCnDnMeasured`).

| Plain call | Uncertain call |
| --- | --- |
| `double k = Elliptic.ellipk(0.5);` | `MeasuredResult k = Elliptic.ellipk(new Measured(0.5, 0.01));` |
| `double s = Elliptic.jacobiSn(0.7, 0.05);` | `MeasuredResult s = Elliptic.jacobiSn(new Measured(0.7, 0.002), Measured.exact(0.05));` |

`k.value()` has the bits of the plain result. `k.stdDev()` is the standard deviation, `k.gradient()` the partial derivatives, and `k.warnings()` the `near_limit` warnings (a nominal value within 2 standard deviations of the limit of an input). A warning is also in `toString()` and in one `System.Logger` WARNING. An output that is unavailable gives `isAvailable() == false`; `value()` then throws `EllipticException` with kind `UNAVAILABLE` and the reason. A negative, infinite or NaN `stdDev` throws kind `BAD_STD_DEV` with the field `std_dev`.
`Elliptic.propagate("jacobi_sn", values, stdDevs, corr)` takes arrays and a correlation matrix (n x n, row-major, or null for the identity).
The functions that take a Complex number are not in this scope: see `docs/uncertainty-scope.md`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

### Tests

`tools/gate.sh` compiles the Java code with `-Xlint:all -Werror` and runs `CoverageTest` (each C function has a Java method), `ReplayTest` (the fixture tables of `tests/fixtures`), `ErrorTest` and `ThreadsTest`.
