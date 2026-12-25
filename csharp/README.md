# RiceMath.EllipticModular, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
The assembly `RiceMath.EllipticModular` calls the C library of this repository. It targets `net10.0` and has no other package.
You give the library a number. It gives back the value, or an `EllipticException` when the input is not valid.

## Install

Use .NET 10 or later. Add the package. It holds the C library, so you install nothing else:

```sh
dotnet add package RiceMath.EllipticModular
```

The package has the C library in `runtimes/<rid>/native/` for `linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
There is no library for `win-arm64`: the repository does not build the C library for that platform. On it, build the C library yourself and set the variable below.

To build from a checkout of the repository instead:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
dotnet build csharp/src/RiceMath.EllipticModular.csproj
```

The assembly finds the C library in this order:

1. The file named by the environment variable `RICEMATH_ELLIPTIC_MODULAR_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` next to your program.
3. The system search, for the file `libricemath_elliptic_modular_capi.so` (Linux), `libricemath_elliptic_modular_capi.dylib` (macOS) or `ricemath_elliptic_modular_capi.dll` (Windows).

When none works, the call throws a `DllNotFoundException`. Its message names the variable and the file name that it expects.

## Quick start

```csharp
using System;
using RiceMath.EllipticModular;

double k = Elliptic.Ellipk(0.5);
Console.WriteLine(k);
SnCnDn r = Elliptic.JacobiSnCnDn(0.5, 0.3);
Console.WriteLine($"{r.Sn} {r.Cn} {r.Dn}");
Console.WriteLine(Elliptic.Version());
```

The program prints:

```text
1.8540746773013717
0.4742156227118206 0.8804087364264624 0.9656789647459512
0.1.2
```

The first line is K(0.5), the complete elliptic integral of the first kind at m = 0.5.

## Precision

A method that takes `double` values works in double precision. A method that takes `float` values works in single precision and returns the `F32` type of the result. A call with an `int` literal picks the single precision form: write `1.0` for double precision.
A complex number is the type `Complex` or `ComplexF32`. A result with more than one part is a `readonly record struct`, for example `SnCnDn`, `Theta` or `Reduced`.

## Errors

A call that the library rejects throws one class, `EllipticException`. It has these properties: `Kind` (an `ErrorKind`), `Position` (the zero-based C argument, or null), `Field` (the name of the input), `Reason`, and, when the library sets them, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. A status code of the C library never reaches your code as a number. The process goes on after an error.

```csharp
try
{
    Elliptic.Ellipk(2.0);
}
catch (EllipticException e)
{
    Console.WriteLine($"{e.Kind} {e.Field} {e.Position}: {e.Reason}");
}
```

This prints:

```text
InvalidInput m 0: outside the domain of the function
```

The C library has two functions that have no public C# method:

- `rm_elliptic_error_kind` turns a status code into the error kind. The assembly calls it inside and gives you the enum `ErrorKind`.
- `rm_elliptic_error_kind_name` gives a text for the kind. The enum has the names, so no text lookup is needed.

The C header has no function that takes a slice and no function that takes a callback, so no method takes a `ReadOnlySpan` or a delegate. A call is one set of numbers in and one result out.

## F# example

```fsharp
open RiceMath.EllipticModular

let k = Elliptic.Ellipk 0.5
printfn "%s" (k.ToString("R"))

try
    Elliptic.Ellipk 2.0 |> ignore
with :? EllipticException as e ->
    printfn "%A %s" e.Kind e.Field
```

This prints `1.8540746773013717` and then `InvalidInput m`.

## Visual Basic example

```vb
Imports System
Imports RiceMath.EllipticModular

Module Example
    Sub Main()
        Console.WriteLine(Elliptic.Ellipk(0.5R).ToString("R"))
        Try
            Elliptic.Ellipk(2.0R)
        Catch e As EllipticException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field)
        End Try
    End Sub
End Module
```

This prints `1.8540746773013717` and then `InvalidInput m`. Write `0.5R` so that Visual Basic picks the double precision method.

## Units and inputs

- `m` is the parameter m = k squared (no unit). `q` is the nome. `tau` is a point in the upper half plane. An angle `phi` is in radians.
- The valid range of each input is in the XML documentation of the method and on the function page of the C library, `docs/c-api.md`.

## Functions

Each section names the double precision method. The single precision method has the same name and `float` arguments.

### Ellipk
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**More detail:** The result is the complete [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) of the first kind, K(m). It grows without limit as `m` goes to 1, so `m` = 1 is an error. The method is the [arithmetic-geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean): each step replaces two numbers by their average and their geometric mean, and the two numbers meet quickly. The formula is K = pi / (2 * AGM(1, sqrt(1 - m))).

**How it fits:** Call [`ellipe`](#ellipe) for the second-kind partner. Call [`nome`](#nome-1) when you need `q` for the same `m`. Use [`ellipf`](#ellipf) when the arc ends at an angle.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number greater than 0. It is pi/2 when `m` is 0.

**It fails when:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### Ellipe
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**More detail:** The result is the complete [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) of the second kind, E(m). It falls from pi/2 at `m` = 0 to 1 at `m` = 1, and it stays finite at both ends. The method is the [arithmetic-geometric mean](https://en.wikipedia.org/wiki/Arithmetic%E2%80%93geometric_mean) with a running sum of the gaps between the two means.

**How it fits:** Pair it with [`ellipk`](#ellipk), which uses the same `m`. Use [`ellipe_incomplete`](#ellipe_incomplete) when the arc ends at an angle.

**Inputs:**
- `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1.

**Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**It fails when:** `m` is not finite or is more than 1. It can fail when the iteration does not settle.

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### Nome
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**More detail:** The result is the [nome](https://en.wikipedia.org/wiki/Nome_(mathematics)) `q` = exp(-pi * K(1 - m) / K(m)). It rises from 0 at `m` = 0 to 1 at `m` = 1. The code uses a fast [series](https://en.wikipedia.org/wiki/Series_(mathematics)) when `m` is up to one half. Above one half it works with the complementary parameter 1 - `m`.

**How it fits:** Pass the result to [`theta3`](#theta3) and the other theta functions. Use [`parameter_from_nome`](#parameter_from_nome) to go back to `m`. Note that `q` = 1 is outside the range of the theta functions.

**Inputs:**
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**It fails when:** `m` is not a number from 0 to 1.

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### ParameterFromNome
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**More detail:** The result is the parameter `m` that belongs to a given nome `q`. It undoes [`nome`](#nome-1). The code first finds a start value from a ratio of [theta function](https://en.wikipedia.org/wiki/Theta_function) values. It then refines it with a few steps of [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method), which uses the slope of the curve to improve a guess each time.

**How it fits:** Call it after [`nome`](#nome-1) to test a round trip. Feed its result to [`ellipk`](#ellipk) or [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn).

**Inputs:**
- `q` (the nome, no unit): a real number from 0 to 1, including both.

**Result:** A real number `m` from 0 to 1.

**It fails when:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### JacobiSn
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**More detail:** The result is sn, the sine-like value, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the sine of the amplitude. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_sn_any_m`](#jacobi_sn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_sn_complex`](#jacobi_sn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### JacobiCn
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**More detail:** The result is cn, the cosine-like value, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the cosine of the amplitude. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_cn_any_m`](#jacobi_cn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_cn_complex`](#jacobi_cn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number from -1 to 1.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### JacobiDn
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**More detail:** The result is dn, the value that tells how fast the amplitude grows, of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. It is the square root of 1 - m * sn^2. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need all three values. Use the [`jacobi_dn_any_m`](#jacobi_dn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_dn_complex`](#jacobi_dn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number. It is never less than the square root of 1 - `m`.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation.

### JacobiAm
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**More detail:** The result is the amplitude: the angle whose sine is sn(`u`, `m`). It grows by about pi for each period of `u`, so it is not limited to one turn. The code builds it from the same [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation) steps that give the other [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions).

**How it fits:** Call [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when you need sn, cn and dn at the same `u`. Call [`jacobi_epsilon`](#jacobi_epsilon) for the integral of dn squared.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A real number, in radians.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1.

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### JacobiSnCnDn
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at the real argument `u` and parameter `m` from 0 to 1. The three values satisfy sn^2 + cn^2 = 1 and dn^2 = 1 - m * sn^2. The method is the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation): a chain of steps that replaces `m` by a smaller one each time, until the problem is nearly a plain sine or cosine. The code then climbs back up the chain.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn), [`jacobi_cn`](#jacobi_cn) or [`jacobi_dn`](#jacobi_dn) when you need one value. Use the [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m) form when `m` is outside 0 to 1, and the [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) form for a complex argument.

**Inputs:**
- `u` (the argument, no unit): any finite real number.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three real numbers: sn, cn and dn.

**It fails when:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### JacobiSnComplex
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**More detail:** The result is sn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes sn from the joined complex values.

### JacobiCnComplex
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**More detail:** The result is cn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_cn`](#jacobi_cn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes cn from the joined complex values.

### JacobiDnComplex
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**More detail:** The result is dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_dn`](#jacobi_dn) for a real argument. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for all three values.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** A complex number.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.

**Method:** It takes dn from the joined complex values.

### JacobiSnCnDnComplex
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) at a complex argument `z`. The code splits `z` into its real and imaginary parts. It evaluates the real functions for each part, then joins them with an addition formula. A [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)), where the value is infinite, gives an error.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) for a real argument. Use [`jacobi_sn_complex`](#jacobi_sn_complex), [`jacobi_cn_complex`](#jacobi_cn_complex) or [`jacobi_dn_complex`](#jacobi_dn_complex) for one value.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `m` (the parameter, no unit): a real number from 0 to 1, including both.

**Result:** Three complex numbers: sn, cn and dn.

**It fails when:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### Theta1
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 1, which is odd in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta1_prime`](#theta1_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### Theta2
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 2, which is even in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta2_prime`](#theta2_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### Theta3
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 3, which is even in `z`. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta3_prime`](#theta3_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### Theta4
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**More detail:** The result is the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 4, which is even in `z`, with alternating signs in its terms. It is a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome `q` and the argument `z`. The code adds terms until the next term is too small to matter. The size of `q` must be at most 0.6, because the series converges slowly near 1.

**How it fits:** Get `q` from [`nome`](#nome-1). Use [`theta4_prime`](#theta4_prime) for the derivative in `z`, or [`theta_tau`](#theta_tau) for all four values from `tau`.

**Inputs:**
- `z` (a complex number, no unit): both parts must be finite.
- `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`THETA_Q_MAX`).

**Result:** A complex number.

**It fails when:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).

**Method:** It adds the terms of its series until the next term is too small to matter.

### DedekindEta
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**More detail:** The result is the [Dedekind eta function](https://en.wikipedia.org/wiki/Dedekind_eta_function) of `tau`, a product that is the base of the discriminant. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) with steps of the [modular group](https://en.wikipedia.org/wiki/Modular_group). It sums the product there and puts back the root of unity (a complex number of size 1) that the steps changed.

**How it fits:** It is the base of [`modular_discriminant`](#modular_discriminant). Use [`reduce_tau`](#reduce_tau) to see the steps that the code takes.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### EisensteinE2
**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E2. E2 is not a true modular function: it gets an extra term when `tau` moves by the [modular group](https://en.wikipedia.org/wiki/Modular_group). The code reduces `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain), sums the series there, and adds the correction term.

**How it fits:** It is the odd one among [`eisenstein_e4`](#eisenstein_e4) and [`eisenstein_e6`](#eisenstein_e6), which need no extra term.

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces tau and sums the E2 series with its modular correction.

### EisensteinE4
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E4: a sum over a lattice of points. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain). It then sums the q-series, a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome of the reduced point. The code puts back the factor of the move, so the result is the value at the original `tau`.

**How it fits:** Use it with [`eisenstein_e6`](#eisenstein_e6) to build [`klein_j`](#klein_j) or [`weierstrass_g2`](#weierstrass_g2).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### EisensteinE6
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**More detail:** The result is the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E6: a sum over a lattice of points. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain). It then sums the q-series, a [series](https://en.wikipedia.org/wiki/Series_(mathematics)) in the nome of the reduced point. The code puts back the factor of the move, so the result is the value at the original `tau`.

**How it fits:** Use it with [`eisenstein_e4`](#eisenstein_e4) to build [`klein_j`](#klein_j) or [`weierstrass_g3`](#weierstrass_g3).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### ModularDiscriminant
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**More detail:** The result is the [modular discriminant](https://en.wikipedia.org/wiki/Modular_discriminant), a number that is never zero in the upper half plane. The code moves `tau` into the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) and uses the q-product, which is a product of terms in the nome. It equals eta to the 24th power.

**How it fits:** It comes from [`dedekind_eta`](#dedekind_eta). It is the denominator in [`klein_j`](#klein_j).

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### KleinJ
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**More detail:** The result is the [Klein j-invariant](https://en.wikipedia.org/wiki/J-invariant): a number that is the same for two lattices of the same shape. The code takes the ratio of E4 cubed to the discriminant, in a scaled form. At `tau` = i the value is 1728.

**How it fits:** It joins [`eisenstein_e4`](#eisenstein_e4) and [`modular_discriminant`](#modular_discriminant). Use [`reduce_tau`](#reduce_tau) to move `tau` first when you need the reduced point.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A complex number. It is 1728 at `tau` = i.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### WeierstrassG2
**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**More detail:** The result is the invariant g2 of the lattice with periods 1 and `tau`. The invariants fix the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). The code scales the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E4 by a constant.

**How it fits:** It builds on [`eisenstein_e4`](#eisenstein_e4). Use it with [`weierstrass_g3`](#weierstrass_g3) to describe the lattice of [`weierstrass_p`](#weierstrass_p).

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E4.

### WeierstrassG3
**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**More detail:** The result is the invariant g3 of the lattice with periods 1 and `tau`. With g2 it fixes the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). The code scales the [Eisenstein series](https://en.wikipedia.org/wiki/Eisenstein_series) E6 by a constant.

**How it fits:** It builds on [`eisenstein_e6`](#eisenstein_e6). Use it with [`weierstrass_g2`](#weierstrass_g2).

**Inputs:**
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It scales the Eisenstein series E6.

### WeierstrassP
**In plain words:** Gives the Weierstrass p value at `z` for periods 1 and `tau`. It is an elliptic function with a double pole at each lattice point.

**More detail:** The result is the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function) P(`z`; `tau`): a function with a double [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)) at each lattice point. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It is the base of [`weierstrass_p_prime`](#weierstrass_p_prime) and [`weierstrass_zeta`](#weierstrass_zeta). Use [`weierstrass_g2`](#weierstrass_g2) and [`weierstrass_g3`](#weierstrass_g3) for its invariants.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

### WeierstrassPPrime
**In plain words:** Gives the rate of change of Weierstrass p with `z`. It uses periods 1 and `tau`.

**More detail:** The result is the derivative of the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function), which has a triple [pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)) at each lattice point. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It is the derivative of [`weierstrass_p`](#weierstrass_p). It uses the same lattice.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values.

### ReduceTau
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**More detail:** The result is a point of the [fundamental domain](https://en.wikipedia.org/wiki/Fundamental_domain) that matches `tau` under the [modular group](https://en.wikipedia.org/wiki/Modular_group). It also holds the matrix of whole numbers `a`, `b`, `c` and `d` that did the move, and `eta_root`. The method shifts `tau` by whole numbers and inverts it, one step at a time, until the point is inside the domain. The whole numbers are exact, so a point very far from the origin is an error.

**How it fits:** The modular functions such as [`dedekind_eta`](#dedekind_eta) and [`klein_j`](#klein_j) call it for you. Use [`Reduced::automorphy_factor`](#reducedautomorphy_factor) to get the factor `c * tau + d` from the result.

**Inputs:**
- `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0.

**Result:** A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**It fails when:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### AutomorphyFactor
The factor `c tau + d` at the original period ratio tau.

### CarlsonRf
**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the first kind, RF(x, y, z). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`ellipf`](#ellipf) for the angle form, or [`carlson_rd`](#carlson_rd) for the second-kind partner.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### CarlsonRd
**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the second kind, RD(x, y, z). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`carlson_rf`](#carlson_rf) for the first-kind partner. Use [`ellipe_incomplete`](#ellipe_incomplete) for an arc ending at an angle.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and above 0; x and y cannot both be 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### CarlsonRc
**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the degenerate form RC(x, y), where two arguments are equal. The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** It is a special case of [`carlson_rf`](#carlson_rf). Use [`carlson_rj`](#carlson_rj) when you need the third-kind form.

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and not 0; negative y selects the Cauchy principal value.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### Ellipf
**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete first kind F(phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellipk`](#ellipk) for the full range. [`jacobi_arcsn`](#jacobi_arcsn) inverts it.

**Inputs:**
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### EllipeIncomplete
**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete second kind E(phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RD with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellipe`](#ellipe) for the full range. It pairs with [`ellipf`](#ellipf).

**Inputs:**
- `phi` (double, radians): Finite.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### CarlsonRj
**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form of the third kind, RJ(x, y, z, p). The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. Duplication repeats a step that shrinks the spread of the arguments, and a short series finishes the job when they are nearly equal. The arguments must be finite and at least 0.

**How it fits:** Use [`carlson_rc`](#carlson_rc) for the degenerate case. Use [`ellippi`](#ellippi) for the angle form.

**Inputs:**
- `x` (double, none): Finite and at least 0; at most one of x, y and z may be 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.
- `p` (double, none): Finite and above 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It uses Carlson duplication and a series near equal arguments.

### CarlsonRg
**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**More detail:** The result is the symmetric form RG(x, y, z), which gives the second-kind integral. The [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form) are integrals that treat their arguments alike, so many other [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral)s can be written with them. It uses RF and RD in one formula and has separate formulas for arguments equal to 0. The arguments must be finite and at least 0.

**How it fits:** It builds on [`carlson_rf`](#carlson_rf) and [`carlson_rd`](#carlson_rd).

**Inputs:**
- `x` (double, none): Finite and at least 0.
- `y` (double, none): Finite and at least 0.
- `z` (double, none): Finite and at least 0.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It combines RF and RD, with separate formulas at zero arguments.

### Ellippi
**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**More detail:** The result is the complete third kind Pi(n | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RJ. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellippi_incomplete`](#ellippi_incomplete) when the arc ends at an angle. See [`ellipk`](#ellipk) for the first kind.

**Inputs:**
- `n` (double, none): Finite and below 1.
- `m` (double, none): Finite and below 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### EllippiIncomplete
**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**More detail:** The result is the incomplete third kind Pi(n; phi | m) [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral). It uses RF and RJ with arguments from the sine and cosine of the angle. The code reduces the angle to a small range first when needed, then applies the [Carlson symmetric forms](https://en.wikipedia.org/wiki/Carlson_symmetric_form).

**How it fits:** Use [`ellippi`](#ellippi) for the full range. It builds on [`carlson_rj`](#carlson_rj).

**Inputs:**
- `n` (double, none): Finite and below 1.
- `phi` (double, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2.
- `m` (double, none): Finite and at most 1.

**Result:** The value of the integral. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the angle when needed and uses Carlson symmetric integrals.

### JacobiSnCnDnAnyM
**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is sn, cn and dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** Fields `sn`, `cn` and `dn` are the three real Jacobi values, each a real number. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### JacobiSnAnyM
**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is sn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_sn`](#jacobi_sn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_sn_complex`](#jacobi_sn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi sn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### JacobiCnAnyM
**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is cn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_cn`](#jacobi_cn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_cn_complex`](#jacobi_cn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi cn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### JacobiDnAnyM
**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**More detail:** The result is dn of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions) for any real `m`, including negative `m` and `m` above 1. The code maps the parameter into 0 to 1 with a known transformation, then applies the [descending Landen transformation](https://en.wikipedia.org/wiki/Landen%27s_transformation). It then maps the answer back to the original `m`.

**How it fits:** Use [`jacobi_dn`](#jacobi_dn) when `m` is in 0 to 1: it has fewer steps. Use [`jacobi_dn_complex`](#jacobi_dn_complex) for a complex argument.

**Inputs:**
- `u` (double, none): Finite; its scaled value must also be finite.
- `m` (double, none): Any finite number.

**Result:** The real Jacobi dn value. No unit.

**It fails when:** An input violates these limits, or the Landen iteration reaches its limit.

**Method:** It transforms the parameter into 0 to 1 and uses the descending Landen method.

### JacobiArcsn
**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from an `sn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_sn`](#jacobi_sn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### JacobiArccn
**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from a `cn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_cn`](#jacobi_cn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from -1 to 1.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### JacobiArcdn
**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**More detail:** The result is the inverse of the [Jacobi elliptic functions](https://en.wikipedia.org/wiki/Jacobi_elliptic_functions): it finds `u` from a `dn` value. The code turns the value into an angle and evaluates the incomplete first-kind integral [`ellipf`](#ellipf) there. The Result paragraph gives the range of `u`. At `m` = 1 the end point has no finite result.

**How it fits:** It undoes [`jacobi_dn`](#jacobi_dn). It builds on [`ellipf`](#ellipf).

**Inputs:**
- `x` (double, none): Finite, from sqrt(1 - m) to 1.
- `m` (double, none): Finite, above 0 and at most 1.

**Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It converts the value to an angle and evaluates the incomplete first-kind integral.

### JacobiEpsilon
**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**More detail:** The result is the Jacobi epsilon function: the incomplete second-kind [elliptic integral](https://en.wikipedia.org/wiki/Elliptic_integral) E at the amplitude of `u`. It is the integral of dn squared. The code evaluates E(am(`u` | `m`) | `m`).

**How it fits:** It builds on [`jacobi_am`](#jacobi_am) and [`ellipe_incomplete`](#ellipe_incomplete). It is part of [`jacobi_zeta`](#jacobi_zeta).

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi epsilon value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m).

### JacobiZeta
**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**More detail:** The result is the [Jacobi zeta function](https://en.wikipedia.org/wiki/Jacobi_zeta_function), the part of epsilon that is not a straight line in `u`. It equals E(am(`u`)) - `u` * E(m) / K(m). At `m` = 1 the code uses a ratio of 0.

**How it fits:** It builds on [`jacobi_epsilon`](#jacobi_epsilon), [`ellipe`](#ellipe) and [`ellipk`](#ellipk).

**Inputs:**
- `u` (double, none): Finite.
- `m` (double, none): Finite, from 0 to 1.

**Result:** The real Jacobi zeta value. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It evaluates E(am(u | m) | m) and subtracts u E(m)/K(m), with a zero ratio at m = 1.

### Theta1Prime
**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 1 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta1`](#theta1). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### Theta2Prime
**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 2 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta2`](#theta2). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### Theta3Prime
**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 3 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta3`](#theta3). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### Theta4Prime
**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**More detail:** The result is the derivative of the [theta function](https://en.wikipedia.org/wiki/Theta_function) of kind 4 with respect to `z`. The derivative is the rate at which the function changes. The code differentiates the [series](https://en.wikipedia.org/wiki/Series_(mathematics)) term by term and restores the factors that argument reduction takes out.

**How it fits:** It pairs with [`theta4`](#theta4). The functions [`weierstrass_zeta`](#weierstrass_zeta) and [`weierstrass_sigma`](#weierstrass_sigma) use such derivatives.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `q` (rm_elliptic_complex, none): Both parts finite; size at most 0.6.

**Result:** Fields `re` and `im` are the real and imaginary parts of the derivative, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It differentiates the theta series and restores the factors from argument reduction.

### ThetaTau
**In plain words:** Gives all four theta values from the point `tau`. Use it when the nome is too large for the functions that take `q` directly.

**More detail:** The result is all four [theta function](https://en.wikipedia.org/wiki/Theta_function) values for the nome of `tau`, so the series are summed in one pass. The nome is exp(i*pi*`tau`), and the code uses the continuous root exp(i*pi*`tau`/4) so that the value does not jump. It first moves `tau` with the [modular group](https://en.wikipedia.org/wiki/Modular_group).

**How it fits:** It is the `tau` form of [`theta1`](#theta1) to [`theta4`](#theta4). [`weierstrass_p`](#weierstrass_p) uses the same kind of values.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `theta1`, `theta2`, `theta3` and `theta4` hold the four values. Each is a complex number with real part `re` and imaginary part `im`. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It transforms tau and sums the theta series with the continuous root exp(i*pi*tau/4).

### WeierstrassZeta
**In plain words:** Gives the Weierstrass zeta value at `z` for periods 1 and `tau`. Its rate of change is minus Weierstrass p.

**More detail:** The result is the Weierstrass zeta function, the negative integral of the [Weierstrass elliptic function](https://en.wikipedia.org/wiki/Weierstrass_elliptic_function). It is not periodic: it gains a constant when `z` moves by a lattice step. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values and a theta derivative (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It pairs with [`weierstrass_p`](#weierstrass_p) and [`weierstrass_sigma`](#weierstrass_sigma).

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; avoid lattice points a + b*tau for integers a and b.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

### WeierstrassSigma
**In plain words:** Gives the Weierstrass sigma value at `z` for periods 1 and `tau`. It is zero at lattice points and approaches `z` near zero.

**More detail:** The result is the Weierstrass sigma function, whose zeros are the lattice points. Its log-derivative is the zeta function. The lattice has the periods 1 and `tau`. The code reduces the lattice with the [modular group](https://en.wikipedia.org/wiki/Modular_group) and evaluates theta values and a theta derivative (each a [theta function](https://en.wikipedia.org/wiki/Theta_function) value).

**How it fits:** It builds on [`weierstrass_zeta`](#weierstrass_zeta). See [`weierstrass_p`](#weierstrass_p) for the elliptic function.

**Inputs:**
- `z` (rm_elliptic_complex, none): Both parts finite; lattice points give zero.
- `tau` (rm_elliptic_complex, none): Both parts finite; imaginary part above 0.

**Result:** Fields `re` and `im` are the real and imaginary parts, each a real number. No unit.

**It fails when:** An input violates these limits; reduction or a series fails, or the result is not finite.

**Method:** It reduces the lattice and uses theta values and a theta derivative.

### CurveDiscriminant
**In plain words:** Gives the discriminant of the curve y^2 = x^3 + a x + b as an exact whole number. A curve is smooth when this number is not 0.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_j_invariant](#curve_j_invariant).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveJInvariant
**In plain words:** Gives the j-invariant of the curve y^2 = x^3 + a x + b as a double. Two curves over the complex numbers are the same shape when their j-invariants are equal.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_discriminant](#curve_discriminant).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveJInvariantFraction
**In plain words:** Gives the j-invariant of the curve as a reduced fraction of two exact whole numbers. The denominator is above 0.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_j_invariant](#curve_j_invariant).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveIsOnCurve
**In plain words:** Tells if a point is on the curve y^2 = x^3 + a x + b over the field with p elements. The answer is 1 for yes and 0 for no.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_j_invariant_fraction](#curve_j_invariant_fraction).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveNeg
**In plain words:** Gives the negative of a point of the curve over the field with p elements. The negative has the same x and the opposite y.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_is_on_curve](#curve_is_on_curve).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveAdd
**In plain words:** Adds two points of the curve over the field with p elements by the chord and tangent rule. The point at infinity is the zero.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_neg](#curve_neg).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveDouble
**In plain words:** Gives twice a point of the curve over the field with p elements.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_add](#curve_add).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveScalarMul
**In plain words:** Gives the point k times P on the curve over the field with p elements. For k = 0 the answer is the point at infinity.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_double](#curve_double).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurvePointCount
**In plain words:** Counts the points of the curve over the field with p elements, with the point at infinity. It picks the Legendre sum for small p and baby steps and giant steps for large p.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_scalar_mul](#curve_scalar_mul).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurvePointCountLegendre
**In plain words:** Counts the points of the curve over the field with p elements by the sum of Legendre symbols. It is slow for large p.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_point_count](#curve_point_count).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurvePointCountBsgs
**In plain words:** Counts the points of the curve over the field with p elements by baby steps and giant steps. It can give no_convergence for a very small p.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_point_count_legendre](#curve_point_count_legendre).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### FrobeniusTrace
**In plain words:** Gives the Frobenius trace a_p = p + 1 - count from the number of points. The trace must not be larger than 2 sqrt(p) in size.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_is_prime](#curve_is_prime).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### SatoTateAngle
**In plain words:** Gives the angle whose cosine is a_p / (2 sqrt(p)), in radians. Over many primes these angles follow the Sato-Tate law.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [frobenius_trace](#frobenius_trace).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### EulerFactor
**In plain words:** Gives the local factor of the L-series at the prime p and the real number s. Give good = 1 for a prime of good reduction and 0 for a bad prime.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [sato_tate_angle](#sato_tate_angle).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurvePointCountWorkLen
**In plain words:** Gives the number of 64-bit values of work memory that the point count needs for the prime p. You give that memory to the count.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_point_count_bsgs](#curve_point_count_bsgs).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### CurveIsPrime
**In plain words:** Tells if a whole number is prime. The answer is 1 for yes and 0 for no.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [curve_point_count_work_len](#curve_point_count_work_len).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### LCoefficients
**In plain words:** Builds the coefficients a(1) to a(n) of the L-series from the traces at the primes. Index i stands for the number i + 1.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [euler_factor](#euler_factor).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### LSeries
**In plain words:** Adds up a(n) n^(-s) for the given coefficients and gives a bound of the part that is left out. The bound is infinite when none is known.

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [l_coefficients](#l_coefficients).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

### LValueAt1
**In plain words:** Gives the value of the L-series at s = 1 from the coefficients, the conductor and the root number (1 or -1).

**More detail:** The function is the Rust function of the same name in the module `curve`. See `docs/expansion/curves-over-prime-fields.md` for the method and the measured accuracy.

**How it fits:** It is one of the curve functions. The C library has it now; the other languages follow in later tasks. See also [l_series](#l_series).

**Inputs:** See the C page. Whole numbers are exact.

**Result:** See the C page.

**It fails when:** An input is outside its limits (for example p is not prime) or a pointer is null.

**Method:** See `docs/expansion/curves-over-prime-fields.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### ThetaQMax
The largest modulus of the nome q that the theta functions accept (a plain number).

### ReduceMaxSteps
The step limit of `ReduceTau`, as a count.

### Version
The version text of the C library.

## Release notes

- 0.1.2: the first release of the C# assembly. It has a method for each function of the C library, a single exception class and the loader above.

More: https://github.com/ricemath/ricemath-elliptic-modular/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
