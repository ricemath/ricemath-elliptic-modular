# ellipticmodular, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
The Go package `ellipticmodular` works with `float32` and `float64` numbers. It is pure Go and needs no other module.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/elliptic-modular.svg)](https://pkg.go.dev/ricemath.com/elliptic-modular)

## Install

Install the module with the Go tool. Version 0.1.2 is on proxy.golang.org:

```sh
go get ricemath.com/elliptic-modular@v0.1.2
```

To build it from a checkout of this repository instead:

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular/go
go test ./...
```

- Go 1.24 or later is needed.
- The module path is `ricemath.com/elliptic-modular`.
- The package needs no cgo. It runs on each platform that Go supports.
- Import line: `import ellipticmodular "ricemath.com/elliptic-modular"`

To use the module in your own program, add the checkout to a Go workspace (run this in the folder of your program):

```sh
go work init . ../ricemath-elliptic-modular/go
```

## Quick start

This program gets a result. `Ellipk` gives the complete elliptic integral K for the parameter `m`.

```go
package main

import (
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

func main() {
	k, err := ellipticmodular.Ellipk(0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("ellipk: %.10g\n", k)
}
```

```text
ellipk: 1.570796327
```

This program shows an error. The value `m` = 1 has no finite result, so the call gives an error that you can test.

```go
package main

import (
	"errors"
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

func main() {
	_, err := ellipticmodular.Ellipk(1.0)
	fmt.Printf("no value: %t\n", errors.Is(err, ellipticmodular.ErrNoValue))
	var detail *ellipticmodular.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
no value: true
reason: K(1) is infinite
error: no value: K(1) is infinite
```

## Functions

Each name in the table links to its section.
The package has one set of generic functions: a call with a `float32` input gives a `float32` result, and a call with a `float64` input gives a `float64` result. Each section below shows the form for both types.

| Function | Use |
|---|---|
| [`Ellipk`](#ellipk) | Gives the quarter length of the swing path for a pendulum, in a scaled form. |
| [`Ellipe`](#ellipe) | Gives the arc length of an ellipse, in a scaled form. |
| [`Nome`](#nome) | Turns the parameter `m` into the nome `q`. |
| [`ParameterFromNome`](#parameterfromnome) | Turns the nome `q` back into the parameter `m`. |
| [`JacobiSnCnDn`](#jacobisncndn) | Gives the three Jacobi values for one input, in one call. |
| [`JacobiSn`](#jacobisn) | Tells you the sine-like Jacobi value. |
| [`JacobiCn`](#jacobicn) | Tells you the cosine-like Jacobi value. |
| [`JacobiDn`](#jacobidn) | Tells you the third Jacobi value, dn. |
| [`JacobiAm`](#jacobiam) | Tells you the angle of the swing, in radians, that matches the input `u`. |
| [`JacobiSnCnDnComplex`](#jacobisncndncomplex) | Gives the three Jacobi values for a complex input, in one call. |
| [`JacobiSnComplex`](#jacobisncomplex) | Tells you the sine-like Jacobi value for a complex input. |
| [`JacobiCnComplex`](#jacobicncomplex) | Tells you the cosine-like Jacobi value for a complex input. |
| [`JacobiDnComplex`](#jacobidncomplex) | Tells you the third Jacobi value for a complex input. |
| [`Theta1`](#theta1) | Tells you the value of the theta function number 1 at the point `z`. |
| [`Theta2`](#theta2) | Tells you the value of the theta function number 2 at the point `z`. |
| [`Theta3`](#theta3) | Tells you the value of the theta function number 3 at the point `z`. |
| [`Theta4`](#theta4) | Tells you the value of the theta function number 4 at the point `z`. |
| [`DedekindEta`](#dedekindeta) | Tells you the Dedekind eta value at `tau`. |
| [`EisensteinE4`](#eisensteine4) | Tells you the Eisenstein series E4 at `tau`. |
| [`EisensteinE6`](#eisensteine6) | Tells you the Eisenstein series E6 at `tau`. |
| [`ModularDiscriminant`](#modulardiscriminant) | Tells you the modular discriminant at `tau`. |
| [`KleinJ`](#kleinj) | Tells you the Klein j-invariant at `tau`. |
| [`ReduceTau`](#reducetau) | Moves `tau` to the point of the same family that is easiest to use. |
| [`EllipeIncomplete`](#ellipeincomplete) | Gives the arc length of an ellipse up to the angle `phi`. |
| [`Ellipf`](#ellipf) | Gives the incomplete elliptic integral of the first kind up to the angle `phi`. |
| [`Ellippi`](#ellippi) | Gives the complete elliptic integral of the third kind. |
| [`EllippiIncomplete`](#ellippiincomplete) | Gives the incomplete elliptic integral of the third kind up to the angle `phi`. |
| [`CarlsonRf`](#carlsonrf) | Gives Carlson's symmetric integral RF. |
| [`CarlsonRd`](#carlsonrd) | Gives Carlson's symmetric integral RD. |
| [`CarlsonRc`](#carlsonrc) | Gives Carlson's degenerate integral RC. |
| [`CarlsonRj`](#carlsonrj) | Gives Carlson's symmetric integral RJ. |
| [`CarlsonRg`](#carlsonrg) | Gives Carlson's symmetric integral RG. |
| [`JacobiSnAnyM`](#jacobisnanym) | Gives sn(u|m) for any real `m`, also below 0 or above 1. |
| [`JacobiCnAnyM`](#jacobicnanym) | Gives cn(u|m) for any real `m`, also below 0 or above 1. |
| [`JacobiDnAnyM`](#jacobidnanym) | Gives dn(u|m) for any real `m`, also below 0 or above 1. |
| [`JacobiSnCnDnAnyM`](#jacobisncndnanym) | Gives the three Jacobi values for any real `m`, in one call. |
| [`JacobiArcsn`](#jacobiarcsn) | Gives the argument `u` for which sn(u|m) equals `x`. |
| [`JacobiArccn`](#jacobiarccn) | Gives the argument `u` for which cn(u|m) equals `x`. |
| [`JacobiArcdn`](#jacobiarcdn) | Gives the argument `u` for which dn(u|m) equals `x`. |
| [`JacobiEpsilon`](#jacobiepsilon) | Gives Jacobi's epsilon function: the arc-length integral up to the amplitude of `u`. |
| [`JacobiZeta`](#jacobizeta) | Gives Jacobi's zeta function. |
| [`Theta1Prime`](#theta1prime) | Gives the derivative of theta 1 with respect to `z`. |
| [`Theta2Prime`](#theta2prime) | Gives the derivative of theta 2 with respect to `z`. |
| [`Theta3Prime`](#theta3prime) | Gives the derivative of theta 3 with respect to `z`. |
| [`Theta4Prime`](#theta4prime) | Gives the derivative of theta 4 with respect to `z`. |
| [`ThetaTau`](#thetatau) | Gives all four theta values from `tau` in one call. |
| [`EisensteinE2`](#eisensteine2) | Gives the quasi-modular series E2 at `tau`. |
| [`WeierstrassG2`](#weierstrassg2) | Gives the Weierstrass invariant g2 of the lattice with periods 1 and `tau`. |
| [`WeierstrassG3`](#weierstrassg3) | Gives the Weierstrass invariant g3 of the lattice with periods 1 and `tau`. |
| [`WeierstrassP`](#weierstrassp) | Gives the Weierstrass function p at the point `z` for the lattice with periods 1 and `tau`. |
| [`WeierstrassPPrime`](#weierstrasspprime) | Gives the Weierstrass function p' at the point `z` for the lattice with periods 1 and `tau`. |
| [`WeierstrassZeta`](#weierstrasszeta) | Gives the Weierstrass function zeta at the point `z` for the lattice with periods 1 and `tau`. |
| [`WeierstrassSigma`](#weierstrasssigma) | Gives the Weierstrass function sigma at the point `z` for the lattice with periods 1 and `tau`. |

### `Ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `func Ellipk[T Float](m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | the parameter m = k² | finite; not more than 1 |

- **Result:** `T`, no unit: K(m). It is greater than 0, and it is π/2 when `m` is 0.
- **Errors:** each error is a `Ellipk` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `*NoValueError`: `m` is 1, where the value is infinite. Give `m` below 1.
  - `*NoConvergenceError`: the AGM does not settle in 40 steps. Change `m` a little.
- **Example:**

```go
v, err := ellipticmodular.Ellipk(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.854074677
```

- **Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `Ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

- **Call:** `func Ellipe[T Float](m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | the parameter m = k² | finite; not more than 1 |

- **Result:** `T`, no unit: E(m). It is π/2 when `m` is 0 and 1 when `m` is 1.
- **Errors:** each error is a `Ellipe` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is more than 1. Give a finite `m` of 1 or less.
  - `*NoValueError`: the result overflows. Use `float64`.
  - `*NoConvergenceError`: the AGM does not settle in 40 steps. Change `m` a little.
- **Example:**

```go
v, err := ellipticmodular.Ellipe(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.350643881
```

- **Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `Nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

- **Call:** `func Nome[T Float](m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: the nome `q`, from 0 to 1. The ends 0 and 1 give 0 and 1.
- **Errors:** each error is a `Nome` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not a number from 0 to 1. Give `m` from 0 to 1.
- **Example:**

```go
v, err := ellipticmodular.Nome(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.04321391826
```

- **Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `ParameterFromNome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

- **Call:** `func ParameterFromNome[T Float](q T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | none | the nome | finite, 0 to 1 |

- **Result:** `T`, no unit: the parameter `m`, from 0 to 1.
- **Errors:** each error is a `ParameterFromNome` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` is not a number from 0 to 1. Give `q` from 0 to 1.
  - `*NoConvergenceError`: the iteration does not settle. Change `q` a little.
- **Example:**

```go
v, err := ellipticmodular.ParameterFromNome(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.8024032982
```

- **Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `JacobiSnCnDn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

- **Call:** `func JacobiSnCnDn[T Float](u, m T) (sn, cn, dn T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** Three `T` values, no unit: `sn`, `cn` and `dn`.
- **Errors:** each error is a `JacobiSnCnDn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first). Give `m` from 0 to 1 and a finite `u`.
  - `*NoConvergenceError`: the Landen iteration does not settle in 30 steps. Change the input a little. Report the input if this stays.
- **Example:**

```go
sn, cn, dn, err := ellipticmodular.JacobiSnCnDn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g\n", sn, cn, dn)
```

```text
0.4707504737 0.8822663949 0.9429724258
```

- **Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `JacobiSn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

- **Call:** `func JacobiSn[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: sn(u|m), a real number from -1 to 1.
- **Errors:** each error is a `JacobiSn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first). Give `m` from 0 to 1 and a finite `u`.
  - `*NoConvergenceError`: the Landen iteration does not settle in 30 steps. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiSn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.4707504737
```

- **Method:** It uses the descending Landen transformation.

### `JacobiCn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

- **Call:** `func JacobiCn[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: cn(u|m), a real number from -1 to 1.
- **Errors:** each error is a `JacobiCn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first). Give `m` from 0 to 1 and a finite `u`.
  - `*NoConvergenceError`: the Landen iteration does not settle in 30 steps. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiCn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.8822663949
```

- **Method:** It uses the descending Landen transformation.

### `JacobiDn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

- **Call:** `func JacobiDn[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: dn(u|m), a real number not less than the square root of 1 - `m`.
- **Errors:** each error is a `JacobiDn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first). Give `m` from 0 to 1 and a finite `u`.
  - `*NoConvergenceError`: the Landen iteration does not settle in 30 steps. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiDn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.9429724258
```

- **Method:** It uses the descending Landen transformation.

### `JacobiAm`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

- **Call:** `func JacobiAm[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, in radians: the amplitude am(u|m).
- **Errors:** each error is a `JacobiAm` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first). Give `m` from 0 to 1 and a finite `u`.
  - `*NoConvergenceError`: the Landen iteration does not settle in 30 steps. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiAm(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.4901412054
```

- **Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `JacobiSnCnDnComplex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

- **Call:** `func JacobiSnCnDnComplex[T Float](z Complex[T], m T) (sn, cn, dn Complex[T], err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | none | the point | both parts finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** Three `Complex[T]` values, no unit: `sn`, `cn` and `dn`.
- **Errors:** each error is a `JacobiSnCnDnComplex` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `z` is not finite, or `m` is not finite or is outside 0 to 1. Give a finite `z` and `m` from 0 to 1.
  - `*NoValueError`: `z` is at a pole, or the result is not a finite number of the type. Move `z` away from the pole.
  - `*NoConvergenceError`: an iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
sn, cn, dn, err := ellipticmodular.JacobiSnCnDnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g) (%.10g, %.10g) (%.10g, %.10g)\n", sn.Re, sn.Im, cn.Re, cn.Im, dn.Re, dn.Im)
```

```text
(0.3018489095, 0.1885966768) (0.9735886811, -0.05847202451) (0.9864383368, -0.02885517478)
```

- **Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `JacobiSnComplex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

- **Call:** `func JacobiSnComplex[T Float](z Complex[T], m T) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | none | the point | both parts finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `Complex[T]`, no unit: sn(z|m).
- **Errors:** each error is a `JacobiSnComplex` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `z` is not finite, or `m` is not finite or is outside 0 to 1. Give a finite `z` and `m` from 0 to 1.
  - `*NoValueError`: `z` is at a pole, or the result is not a finite number of the type. Move `z` away from the pole.
  - `*NoConvergenceError`: an iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiSnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.3018489095, 0.1885966768)
```

- **Method:** It takes sn from the joined complex values.

### `JacobiCnComplex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

- **Call:** `func JacobiCnComplex[T Float](z Complex[T], m T) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | none | the point | both parts finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `Complex[T]`, no unit: cn(z|m).
- **Errors:** each error is a `JacobiCnComplex` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `z` is not finite, or `m` is not finite or is outside 0 to 1. Give a finite `z` and `m` from 0 to 1.
  - `*NoValueError`: `z` is at a pole, or the result is not a finite number of the type. Move `z` away from the pole.
  - `*NoConvergenceError`: an iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiCnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.9735886811, -0.05847202451)
```

- **Method:** It takes cn from the joined complex values.

### `JacobiDnComplex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

- **Call:** `func JacobiDnComplex[T Float](z Complex[T], m T) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | none | the point | both parts finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `Complex[T]`, no unit: dn(z|m).
- **Errors:** each error is a `JacobiDnComplex` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `z` is not finite, or `m` is not finite or is outside 0 to 1. Give a finite `z` and `m` from 0 to 1.
  - `*NoValueError`: `z` is at a pole, or the result is not a finite number of the type. Move `z` away from the pole.
  - `*NoConvergenceError`: an iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
v, err := ellipticmodular.JacobiDnComplex(z, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.9864383368, -0.02885517478)
```

- **Method:** It takes dn from the joined complex values.

### `Theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

- **Call:** `func Theta1[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, no unit: theta 1 at `z` and `q`.
- **Errors:** each error is a `Theta1` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta1(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.3732138945, 0.1228003538)
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `Theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

- **Call:** `func Theta2[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, no unit: theta 2 at `z` and `q`.
- **Errors:** each error is a `Theta2` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta2(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1.352985366, 0.1427160243)
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `Theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

- **Call:** `func Theta3[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, no unit: theta 3 at `z` and `q`.
- **Errors:** each error is a `Theta3` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta3(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1.360783631, 0.1253241772)
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `Theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

- **Call:** `func Theta4[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, no unit: theta 4 at `z` and `q`.
- **Errors:** each error is a `Theta4` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta4(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.6417947488, -0.1204915776)
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `DedekindEta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `func DedekindEta[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: eta(tau).
- **Errors:** each error is a `DedekindEta` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.DedekindEta(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.7482213591, 0.0482924443)
```

- **Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `EisensteinE4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

- **Call:** `func EisensteinE4[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: E4(tau).
- **Errors:** each error is a `EisensteinE4` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE4(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.9978561505, 0.2390953851)
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `EisensteinE6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

- **Call:** `func EisensteinE6[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: E6(tau).
- **Errors:** each error is a `EisensteinE6` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE6(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1.016507249, -0.5019926637)
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `ModularDiscriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

- **Call:** `func ModularDiscriminant[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: the discriminant at `tau`.
- **Errors:** each error is a `ModularDiscriminant` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.ModularDiscriminant(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(2.381929188e-05, 0.0009960092809)
```

- **Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `KleinJ`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

- **Call:** `func KleinJ[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: j(tau). It is 1728 at `tau` = i.
- **Errors:** each error is a `KleinJ` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.0, 1.0)
v, err := ellipticmodular.KleinJ(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1728, 0)
```

- **Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `ReduceTau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

- **Call:** `func ReduceTau[T Float](tau Complex[T]) (Reduced[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** A `Reduced[T]` value with these fields: `Tau` (`Complex[T]`, the new point), `A`, `B`, `C`, `D` (`int64`, the whole numbers of the matrix) and `EtaRoot` (`uint8`, from 0 to 23).
- **Errors:** each error is a `ReduceTau` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction needs more than 1000 steps. Change `tau` a little.
  - `*NoValueError`: the reduced point is not finite. Use `float64`.
- **Example:**

```go
tau := ellipticmodular.NewComplex(2.3, 0.6)
v, err := ellipticmodular.ReduceTau(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g) %d %d %d %d %d\n", v.Tau.Re, v.Tau.Im, v.A, v.B, v.C, v.D, v.EtaRoot)
```

```text
(0.3333333333, 1.333333333) 1 -3 1 -2 20
```

- **Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `EllipeIncomplete`

**In plain words:** Gives the arc length of an ellipse up to the angle `phi`. You need it when you want part of the curve and not the whole curve.

- **Call:** `func EllipeIncomplete[T Float](phi, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `T` | radians | the amplitude | finite |
| `m` | `T` | none | the parameter m = k² | finite; not more than 1 |

- **Result:** `T`, no unit: E(phi|m).
- **Errors:** each error is a `EllipeIncomplete` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.EllipeIncomplete(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.4899109598
```

- **Method:** It evaluates the integral E(phi|m) of sqrt(1 - m sin²t) from 0 to phi.

### `Ellipf`

**In plain words:** Gives the incomplete elliptic integral of the first kind up to the angle `phi`. You need it for a pendulum that has not yet reached the end of its swing.

- **Call:** `func Ellipf[T Float](phi, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | `T` | radians | the amplitude | finite |
| `m` | `T` | none | the parameter m = k² | finite; not more than 1 |

- **Result:** `T`, no unit: F(phi|m).
- **Errors:** each error is a `Ellipf` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.Ellipf(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.5104671356
```

- **Method:** It evaluates the integral F(phi|m) of 1/sqrt(1 - m sin²t) from 0 to phi.

### `Ellippi`

**In plain words:** Gives the complete elliptic integral of the third kind. You need it when a problem has a third shape number `n` next to `m`.

- **Call:** `func Ellippi[T Float](n, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | none | the characteristic n | finite; below 1 |
| `m` | `T` | none | the parameter m = k² | finite; below 1 |

- **Result:** `T`, no unit: Pi(n|m).
- **Errors:** each error is a `Ellippi` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.Ellippi(0.3, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
2.250376822
```

- **Method:** It evaluates the integral Pi(n|m) of 1/((1 - n sin²t) sqrt(1 - m sin²t)) from 0 to π/2.

### `EllippiIncomplete`

**In plain words:** Gives the incomplete elliptic integral of the third kind up to the angle `phi`.

- **Call:** `func EllippiIncomplete[T Float](n, phi, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | none | the characteristic n | finite; below 1 |
| `phi` | `T` | radians | the amplitude | finite |
| `m` | `T` | none | the parameter m = k² | finite; not more than 1 |

- **Result:** `T`, no unit: Pi(n;phi|m).
- **Errors:** each error is a `EllippiIncomplete` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.EllippiIncomplete(0.3, 0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.5233498151
```

- **Method:** It evaluates the integral Pi(n;phi|m) from 0 to phi.

### `CarlsonRf`

**In plain words:** Gives Carlson's symmetric integral RF. Other elliptic integrals are made from it.

- **Call:** `func CarlsonRf[T Float](x, y, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | argument units | argument x | finite; 0 or more |
| `y` | `T` | argument units | argument y | finite; 0 or more |
| `z` | `T` | argument units | argument z | finite; 0 or more |

- **Result:** `T`, in argument units to the power -1/2: RF(x,y,z).
- **Errors:** each error is a `CarlsonRf` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.CarlsonRf(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.7269459355
```

- **Method:** It evaluates RF = 1/2 times the integral of 1/sqrt((t+x)(t+y)(t+z)) from 0 to infinity.

### `CarlsonRd`

**In plain words:** Gives Carlson's symmetric integral RD. It is the form that goes with the second kind.

- **Call:** `func CarlsonRd[T Float](x, y, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | argument units | argument x | finite; 0 or more |
| `y` | `T` | argument units | argument y | finite; 0 or more |
| `z` | `T` | argument units | argument z | finite; above 0 |

- **Result:** `T`, in argument units to the power -3/2: RD(x,y,z).
- **Errors:** each error is a `CarlsonRd` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.CarlsonRd(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.290460281
```

- **Method:** It evaluates RD = 3/2 times the integral of 1/((t+z) sqrt((t+x)(t+y)(t+z))) from 0 to infinity.

### `CarlsonRc`

**In plain words:** Gives Carlson's degenerate integral RC. A negative `y` gives the principal value.

- **Call:** `func CarlsonRc[T Float](x, y T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | argument units | argument x | finite; 0 or more |
| `y` | `T` | argument units | argument y | finite; not 0 |

- **Result:** `T`, in argument units to the power -1/2: RC(x,y) = RF(x,y,y).
- **Errors:** each error is a `CarlsonRc` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.CarlsonRc(1.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.7853981634
```

- **Method:** It evaluates RC(x,y) = RF(x,y,y) by duplication steps.

### `CarlsonRj`

**In plain words:** Gives Carlson's symmetric integral RJ. It is the form that goes with the third kind.

- **Call:** `func CarlsonRj[T Float](x, y, z, p T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | argument units | argument x | finite; 0 or more |
| `y` | `T` | argument units | argument y | finite; 0 or more |
| `z` | `T` | argument units | argument z | finite; 0 or more |
| `p` | `T` | argument units | argument p | finite; above 0 |

- **Result:** `T`, in argument units to the power -3/2: RJ(x,y,z,p).
- **Errors:** each error is a `CarlsonRj` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.CarlsonRj(1.0, 2.0, 3.0, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.2398480997
```

- **Method:** It evaluates RJ = 3/2 times the integral of 1/((t+p) sqrt((t+x)(t+y)(t+z))) from 0 to infinity.

### `CarlsonRg`

**In plain words:** Gives Carlson's symmetric integral RG. It is the form that goes with the arc length of an ellipsoid.

- **Call:** `func CarlsonRg[T Float](x, y, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | argument units | argument x | finite; 0 or more |
| `y` | `T` | argument units | argument y | finite; 0 or more |
| `z` | `T` | argument units | argument z | finite; 0 or more |

- **Result:** `T`, in argument units to the power 1/2: RG(x,y,z).
- **Errors:** each error is a `CarlsonRg` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.CarlsonRg(1.0, 2.0, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.4018471
```

- **Method:** It combines RF, RD and a square root: RG = (z RF - (x-z)(y-z) RD/3 + sqrt(xy/z))/2.

### `JacobiSnAnyM`

**In plain words:** Gives sn(u|m) for any real `m`, also below 0 or above 1.

- **Call:** `func JacobiSnAnyM[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite; any real value |

- **Result:** `T`, no unit: sn(u|m).
- **Errors:** each error is a `JacobiSnAnyM` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` or `u` is not finite (`m` is checked first). Give finite numbers.
  - `*NoConvergenceError`: the Landen iteration does not settle. Change the input a little.
- **Example:**

```go
v, err := ellipticmodular.JacobiSnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.4535279097
```

- **Method:** It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.

### `JacobiCnAnyM`

**In plain words:** Gives cn(u|m) for any real `m`, also below 0 or above 1.

- **Call:** `func JacobiCnAnyM[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite; any real value |

- **Result:** `T`, no unit: cn(u|m).
- **Errors:** each error is a `JacobiCnAnyM` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` or `u` is not finite (`m` is checked first). Give finite numbers.
  - `*NoConvergenceError`: the Landen iteration does not settle. Change the input a little.
- **Example:**

```go
v, err := ellipticmodular.JacobiCnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.8912420744
```

- **Method:** It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.

### `JacobiDnAnyM`

**In plain words:** Gives dn(u|m) for any real `m`, also below 0 or above 1.

- **Call:** `func JacobiDnAnyM[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite; any real value |

- **Result:** `T`, no unit: dn(u|m).
- **Errors:** each error is a `JacobiDnAnyM` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` or `u` is not finite (`m` is checked first). Give finite numbers.
  - `*NoConvergenceError`: the Landen iteration does not settle. Change the input a little.
- **Example:**

```go
v, err := ellipticmodular.JacobiDnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.8315459414
```

- **Method:** It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.

### `JacobiSnCnDnAnyM`

**In plain words:** Gives the three Jacobi values for any real `m`, in one call.

- **Call:** `func JacobiSnCnDnAnyM[T Float](u, m T) (sn, cn, dn T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite; any real value |

- **Result:** Three `T` values, no unit: `sn`, `cn` and `dn`.
- **Errors:** each error is a `JacobiSnCnDnAnyM` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `m` or `u` is not finite (`m` is checked first). Give finite numbers.
  - `*NoConvergenceError`: the Landen iteration does not settle. Change the input a little.
- **Example:**

```go
sn, cn, dn, err := ellipticmodular.JacobiSnCnDnAnyM(0.5, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g\n", sn, cn, dn)
```

```text
0.4535279097 0.8912420744 0.8315459414
```

- **Method:** It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.

### `JacobiArcsn`

**In plain words:** Gives the argument `u` for which sn(u|m) equals `x`. It is the inverse of sn.

- **Call:** `func JacobiArcsn[T Float](x, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | the value of sn, cn or dn | finite; -1 to 1 (arcdn: from the square root of 1 - m to 1) |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: the argument `u`.
- **Errors:** each error is a `JacobiArcsn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiArcsn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.5356227328
```

- **Method:** It evaluates an incomplete integral of the first kind: arcsn(x|m) = F(a|m), with a the matching angle.

### `JacobiArccn`

**In plain words:** Gives the argument `u` for which cn(u|m) equals `x`. It is the inverse of cn.

- **Call:** `func JacobiArccn[T Float](x, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | the value of sn, cn or dn | finite; -1 to 1 (arcdn: from the square root of 1 - m to 1) |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: the argument `u`.
- **Errors:** each error is a `JacobiArccn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiArccn(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.142429058
```

- **Method:** It evaluates an incomplete integral of the first kind: arccn(x|m) = F(a|m), with a the matching angle.

### `JacobiArcdn`

**In plain words:** Gives the argument `u` for which dn(u|m) equals `x`. It is the inverse of dn.

- **Call:** `func JacobiArcdn[T Float](x, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | none | the value of sn, cn or dn | finite; -1 to 1 (arcdn: from the square root of 1 - m to 1) |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: the argument `u`.
- **Errors:** each error is a `JacobiArcdn` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiArcdn(0.9, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.6887927924
```

- **Method:** It evaluates an incomplete integral of the first kind: arcdn(x|m) = F(a|m), with a the matching angle.

### `JacobiEpsilon`

**In plain words:** Gives Jacobi's epsilon function: the arc-length integral up to the amplitude of `u`.

- **Call:** `func JacobiEpsilon[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: epsilon(u|m) = E(am(u|m)|m).
- **Errors:** each error is a `JacobiEpsilon` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiEpsilon(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.4806251458
```

- **Method:** It computes E(am(u|m)|m).

### `JacobiZeta`

**In plain words:** Gives Jacobi's zeta function. It is epsilon(u|m) minus the straight part u E(m)/K(m).

- **Call:** `func JacobiZeta[T Float](u, m T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `T` | none | the argument | finite |
| `m` | `T` | none | the parameter m = k² | finite, 0 to 1 |

- **Result:** `T`, no unit: zeta(u|m).
- **Errors:** each error is a `JacobiZeta` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: an input is not finite or is outside its limits. Give inputs inside the limits of the table.
  - `*NoValueError`: the value is infinite (for example at `m` = 1) or the result overflows. Move the input away from the singular point.
  - `*NoConvergenceError`: the iteration does not settle. Change the input a little. Report the input if this stays.
- **Example:**

```go
v, err := ellipticmodular.JacobiZeta(0.5, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.1163885005
```

- **Method:** It computes epsilon(u|m) - u E(m)/K(m).

### `Theta1Prime`

**In plain words:** Gives the derivative of theta 1 with respect to `z`.

- **Call:** `func Theta1Prime[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, per radian: the derivative.
- **Errors:** each error is a `Theta1Prime` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta1Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1.206343579, 0.02167921426)
```

- **Method:** It differentiates the series of theta function 1 term by term.

### `Theta2Prime`

**In plain words:** Gives the derivative of theta 2 with respect to `z`.

- **Call:** `func Theta2Prime[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, per radian: the derivative.
- **Errors:** each error is a `Theta2Prime` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta2Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(-0.4408636476, -0.3437819135)
```

- **Method:** It differentiates the series of theta function 2 term by term.

### `Theta3Prime`

**In plain words:** Gives the derivative of theta 3 with respect to `z`.

- **Call:** `func Theta3Prime[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, per radian: the derivative.
- **Errors:** each error is a `Theta3Prime` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta3Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(-0.385798192, -0.3818221141)
```

- **Method:** It differentiates the series of theta function 3 term by term.

### `Theta4Prime`

**In plain words:** Gives the derivative of theta 4 with respect to `z`.

- **Call:** `func Theta4Prime[T Float](z, q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `q` | `Complex[T]` | none | the nome | size below 1; size 0.6 or less for a result |

- **Result:** `Complex[T]`, per radian: the derivative.
- **Errors:** each error is a `Theta4Prime` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `q` has size 1 or more, or a part of `q` or `z` is not finite. Give a finite `z` and a `q` with size below 1.
  - `*UnsupportedError`: the size of `q` is more than 0.6. Use a `q` with size 0.6 or less, or call `ThetaTau`.
  - `*NoConvergenceError`: the series does not settle in 200 terms. Use a `q` of smaller size.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
q := ellipticmodular.NewComplex(0.2, 0.1)
v, err := ellipticmodular.Theta4Prime(z, q)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.4027987586, 0.344797208)
```

- **Method:** It differentiates the series of theta function 4 term by term.

### `ThetaTau`

**In plain words:** Gives all four theta values from `tau` in one call. It works for any `tau` in the upper half plane, also when `|q|` is above 0.6.

- **Call:** `func ThetaTau[T Float](z, tau Complex[T]) ([4]Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | radians | the point | both parts finite |
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** An array of four `Complex[T]` values, no unit: theta 1 to theta 4, with q = exp(iπτ).
- **Errors:** each error is a `ThetaTau` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `tau` is not finite or its imaginary part is 0 or less, or `z` is not finite. Give a valid `tau` and `z`.
  - `*UnsupportedError`: 64 modular steps do not reach a small `q`. Move `tau` nearer to the origin.
  - `*NoConvergenceError`: a series does not settle in 200 terms. Change the input a little.
  - `*NoValueError`: the result overflows. Use `float64`.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.1)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.ThetaTau(z, tau)
if err != nil {
	panic(err)
}
for _, t := range v {
	fmt.Printf("(%.10g, %.10g)\n", t.Re, t.Im)
}
```

```text
(0.2301111411, 0.1273201352)
(0.7987830786, 0.1340015416)
(1.04265405, 0.03250652331)
(0.9573443951, -0.0325050034)
```

- **Method:** It moves `tau` to the fundamental domain with modular steps, and keeps the continuous phase exp(iπτ/4).

### `EisensteinE2`

**In plain words:** Gives the quasi-modular series E2 at `tau`. It does not stay the same under a modular step in the simple way of E4 and E6.

- **Call:** `func EisensteinE2[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, no unit: E2(tau).
- **Errors:** each error is a `EisensteinE2` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.EisensteinE2(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(1.000071462, -0.02391010807)
```

- **Method:** It moves `tau` to the fundamental domain and sums 1 - 24 times the sum of n q^n/(1 - q^n).

### `WeierstrassG2`

**In plain words:** Gives the Weierstrass invariant g2 of the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassG2[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in inverse lattice units to the power 4: g2.
- **Errors:** each error is a `WeierstrassG2` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassG2(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(129.6003475, 31.05341885)
```

- **Method:** It computes g2 = (4π⁴/3) E4.

### `WeierstrassG3`

**In plain words:** Gives the Weierstrass invariant g3 of the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassG3[T Float](tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in inverse lattice units to the power 6: g3.
- **Errors:** each error is a `WeierstrassG3` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give a finite `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is so far from the origin that a whole-number step does not fit in the type. Move `tau` nearer to the origin, or use `float64`.
  - `*NoConvergenceError`: the reduction or the series does not settle. Change `tau` a little. Report the input if this stays.
  - `*NoValueError`: the result is not a finite number of the type. Use `float64`, or a `tau` with a larger imaginary part.
- **Example:**

```go
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassG3(tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(289.5582473, -142.995651)
```

- **Method:** It computes g3 = (8π⁶/27) E6.

### `WeierstrassP`

**In plain words:** Gives the Weierstrass function p at the point `z` for the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassP[T Float](z, tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | lattice units | the point | both parts finite; not a lattice point for P, PPrime and Zeta |
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in inverse squared lattice units: p(z; tau).
- **Errors:** each error is a `WeierstrassP` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `z` is not finite, or `tau` is not valid. Give a finite `z` and a `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is too far from the origin, or a theta step is not supported. Move `tau` nearer to the origin.
  - `*NoConvergenceError`: the reduction or a series does not settle. Change the input a little.
  - `*NoValueError`: `z` is at a pole of the function, or the result overflows. Move `z` away from the lattice points.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassP(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(3.012541372, -6.090966276)
```

- **Method:** It computes p from theta functions of the reduced lattice.

### `WeierstrassPPrime`

**In plain words:** Gives the Weierstrass function p' at the point `z` for the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassPPrime[T Float](z, tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | lattice units | the point | both parts finite; not a lattice point for P, PPrime and Zeta |
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in inverse cubed lattice units: p'(z; tau).
- **Errors:** each error is a `WeierstrassPPrime` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `z` is not finite, or `tau` is not valid. Give a finite `z` and a `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is too far from the origin, or a theta step is not supported. Move `tau` nearer to the origin.
  - `*NoConvergenceError`: the reduction or a series does not settle. Change the input a little.
  - `*NoValueError`: `z` is at a pole of the function, or the result overflows. Move `z` away from the lattice points.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassPPrime(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(11.42497126, 47.23852811)
```

- **Method:** It computes p' from theta functions of the reduced lattice.

### `WeierstrassZeta`

**In plain words:** Gives the Weierstrass function zeta at the point `z` for the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassZeta[T Float](z, tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | lattice units | the point | both parts finite; not a lattice point for P, PPrime and Zeta |
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in inverse lattice units: zeta(z; tau).
- **Errors:** each error is a `WeierstrassZeta` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `z` is not finite, or `tau` is not valid. Give a finite `z` and a `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is too far from the origin, or a theta step is not supported. Move `tau` nearer to the origin.
  - `*NoConvergenceError`: the reduction or a series does not settle. Change the input a little.
  - `*NoValueError`: `z` is at a pole of the function, or the result overflows. Move `z` away from the lattice points.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassZeta(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(2.362147025, -1.639908762)
```

- **Method:** It computes zeta from theta functions of the reduced lattice.

### `WeierstrassSigma`

**In plain words:** Gives the Weierstrass function sigma at the point `z` for the lattice with periods 1 and `tau`.

- **Call:** `func WeierstrassSigma[T Float](z, tau Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `Complex[T]` | lattice units | the point | both parts finite; not a lattice point for P, PPrime and Zeta |
| `tau` | `Complex[T]` | none | the point in the upper half plane | both parts finite; imaginary part above 0 |

- **Result:** `Complex[T]`, in lattice units: sigma(z; tau).
- **Errors:** each error is a `WeierstrassSigma` error that you test with `errors.As` or `errors.Is`.
  - `*InvalidInputError`: `z` is not finite, or `tau` is not valid. Give a finite `z` and a `tau` with imaginary part above 0.
  - `*UnsupportedError`: `tau` is too far from the origin, or a theta step is not supported. Move `tau` nearer to the origin.
  - `*NoConvergenceError`: the reduction or a series does not settle. Change the input a little.
  - `*NoValueError`: `z` is at a pole of the function, or the result overflows. Move `z` away from the lattice points.
- **Example:**

```go
z := ellipticmodular.NewComplex(0.3, 0.2)
tau := ellipticmodular.NewComplex(0.25, 1.1)
v, err := ellipticmodular.WeierstrassSigma(z, tau)
if err != nil {
	panic(err)
}
fmt.Printf("(%.10g, %.10g)\n", v.Re, v.Im)
```

```text
(0.3036364917, 0.200269495)
```

- **Method:** It computes sigma from theta functions of the reduced lattice.

### Curves

The curve API uses methods on `Curve` and `CurveFp`, plus two package functions.
It works with integer coefficients and coordinates, independently of the generic floating-point functions above.
`NewCurve(a, b)` constructs a nonsingular rational curve with `int64` coefficients.
`NewCurveFp(a, b, p)` constructs its reduction over a prime field, where `5 <= p < 2^62`.
Both constructors return a value and an error.

| C header function, without its prefix | Go name | Result or use |
|---|---|---|
| `curve_add` | `CurveFp.Add` | Adds two points. |
| `curve_discriminant` | `Curve.Discriminant` | Returns the exact discriminant as `*big.Int`. |
| `curve_double` | `CurveFp.Double` | Doubles a point. |
| `curve_is_on_curve` | `CurveFp.IsOnCurve` | Tests membership, including infinity. |
| `curve_is_prime` | `IsPrime` | Tests primality of a `uint64`. |
| `curve_j_invariant` | `Curve.JInvariant` | Returns the j-invariant as `float64`, or an error. |
| `curve_j_invariant_fraction` | `Curve.JInvariantFraction` | Returns the reduced numerator and denominator as `*big.Int` values, or an error. |
| `curve_neg` | `CurveFp.Neg` | Negates a point. |
| `curve_point_count` | `CurveFp.PointCount` | Counts points, including infinity, or returns an error. |
| `curve_point_count_bsgs` | `CurveFp.PointCountBSGS` | Counts using baby steps and giant steps, or returns an error. |
| `curve_point_count_legendre` | `CurveFp.PointCountLegendre` | Counts using a sum of Legendre symbols. |
| `curve_point_count_work_len` | `PointCountWorkLen` | Returns the required length of the `[]uint64` work slice. |
| `curve_scalar_mul` | `CurveFp.ScalarMul` | Multiplies a point by a `uint64` scalar. |

`Point{X: x, Y: y}` represents an affine point; `PointInfinity` is the neutral element.
`Add`, `Double`, `Neg` and `ScalarMul` require points on the curve; use `IsOnCurve` to check inputs.
`PointCount` uses the Legendre sum for `p <= 4096` and otherwise uses `PointCountBSGS`.
For the latter, pass `make([]uint64, PointCountWorkLen(p))`; `PointCountBSGS` works for `p >= 101`.
The existing tests in `curve_test.go` replay `tests/data/curve.tsv` for invariants, point counts and the group law.
These methods are not constant time and must not be used for cryptography.

## Errors

A function that can fail returns a value and an `error`. A good call returns a nil error. The library keeps no last-error state.

| Category | Test with `errors.Is` | Type for `errors.As` | Meaning |
|---|---|---|---|
| Invalid input | `ErrInvalidInput` | `*InvalidInputError` (fields `Name`, `Reason`) | An input is not finite or is outside its limits. |
| Unsupported | `ErrUnsupported` | `*UnsupportedError` (fields `Name`, `Reason`) | The input is valid, but it is beyond the range that the package supports. |
| No value | `ErrNoValue` | `*NoValueError` (field `Reason`) | The value is infinite, or the result is not a finite number of the type. |
| No convergence | `ErrNoConvergence` | `*NoConvergenceError` (field `Reason`) | An iteration did not settle in its step limit. |

- Use `errors.Is(err, ellipticmodular.ErrNoValue)` to find the category.
- Use `errors.As(err, &detail)` with a pointer to the error type to read `Name` and `Reason`.
- The quick start above shows both calls.

## Number types

- `Float` is the type set `~float32 | ~float64`. A generic function takes `T Float`. The type of the input sets the precision. `ellipticmodular.Ellipk(float32(0.5))` gives a `float32`. `ellipticmodular.Ellipk(0.5)` gives a `float64`.
- `Complex[T]` is a complex number with the fields `Re` and `Im`, both of type `T`. Make one with `NewComplex(re, im)`, `ComplexFromReal(re)`, `ComplexZero[T]()` or `ComplexOne[T]()`. A function with no input, such as `ComplexZero`, needs the type in square brackets: `ComplexZero[float64]()`.
- `Reduced[T]` is the result of `ReduceTau`. Its fields are `Tau`, `A`, `B`, `C`, `D` and `EtaRoot`. The method `AutomorphyFactor(tau)` gives the number `C * tau + D` for the original `tau`.
- `Version` is the version of this package, as a string.
- The parameter is `m` = k², not the modulus k. Angles are in radians.
- Theta functions of a nome use q = exp(iπτ). Modular series use q = exp(2πiτ).

## Accuracy

- Each Go result was compared with a high-precision reference value (60 digits) from a trusted math package. Go tests replay these reference rows.
- The test allows `|result - reference| <= k * eps * scale`. Here eps is `2^-52` for `float64` and `2^-23` for `float32`. Each row gives its own scale and its own k.
- The report of measured errors is shared with the Rust crate. Its value `worst` is the error divided by `eps * scale`. The largest value in the report is 18140, for `JacobiCn` in `float64`. It is not a promise of relative error.
- Go results are not bit-identical to the results of the Rust crate.
- Theta functions of a nome need `|q| <= 0.6`.

## Release notes

Newest first. This list holds what a Go user can see. The [full change log](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md) has the rest.

- Unreleased: This page lists each function in plain words, with its inputs, limits, result, errors and an example.
- 0.1.2: The Go module is on proxy.golang.org. Install it with `go get ricemath.com/elliptic-modular@v0.1.2`, or build it from a checkout, as the install section says.
- 0.1.1 (Rust crate 2026-12-08): The Go module holds the first Go version of all the functions: elliptic integrals, nome, Jacobi functions, theta functions, modular functions, Weierstrass functions, the `Complex` type and typed errors.

## Help

Open an issue at [the issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).
Give the call, the input, and the Go version.

## Technical notes

- Each release of this module is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [go/CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/CHANGELOG.md).
- The package is a port of the Rust crate of this repository. It uses the standard library only.
- Products that feed a sum are written `T(x*y) + z` so that no processor fuses them into one operation.
- A number with an uncertainty (a value and a `std_dev`) is shown in the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md). Near the end of a range you get the result with a `near_limit` warning. At a jump an output is unavailable, with the reason.
- The guide for maintainers is [docs/go.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/go.md). The API reference is at https://pkg.go.dev/ricemath.com/elliptic-modular.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
