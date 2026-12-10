# ellipticmodular

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/elliptic-modular.svg)](https://pkg.go.dev/ricemath.com/elliptic-modular)

This package calculates elliptic integrals, nomes, Jacobi elliptic functions, theta functions, and modular functions such as the Dedekind eta function and the Klein j-invariant, for `float32` and `float64`.
It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/elliptic-modular@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Ellipk`, `Ellipe` | Complete elliptic integrals of the first and second kind. |
| `Ellipf`, `EllipeIncomplete` | Incomplete elliptic integrals of the first and second kind. |
| `Ellippi`, `EllippiIncomplete` | Complete and incomplete integrals of the third kind. |
| `CarlsonRf`, `CarlsonRd`, `CarlsonRc`, `CarlsonRj`, `CarlsonRg` | Carlson symmetric integrals. |
| `Nome`, `ParameterFromNome` | The nome q and its inverse. |
| `JacobiSnCnDn`, `JacobiSn`, `JacobiCn`, `JacobiDn` | Real Jacobi functions. |
| `JacobiSnCnDnAnyM`, `JacobiSnAnyM`, `JacobiCnAnyM`, `JacobiDnAnyM` | Real Jacobi functions for any m. |
| `JacobiAm`, `JacobiArcsn`, `JacobiArccn`, `JacobiArcdn` | Amplitude and inverse Jacobi functions. |
| `JacobiEpsilon`, `JacobiZeta` | Jacobi epsilon and zeta functions. |
| `JacobiSnCnDnComplex`, `JacobiSnComplex`, `JacobiCnComplex`, `JacobiDnComplex` | Complex Jacobi functions. |
| `Theta1`, `Theta2`, `Theta3`, `Theta4` | Theta functions of a nome. |
| `Theta1Prime`, `Theta2Prime`, `Theta3Prime`, `Theta4Prime` | Derivatives of the theta functions. |
| `ThetaTau` | The four theta functions of tau. |
| `ReduceTau`, `Reduced` | Modular reduction of tau and its result type. |
| `DedekindEta` | Dedekind eta function. |
| `EisensteinE2`, `EisensteinE4`, `EisensteinE6` | Eisenstein series. |
| `ModularDiscriminant`, `KleinJ` | Modular discriminant and Klein j-invariant. |
| `WeierstrassG2`, `WeierstrassG3` | Weierstrass invariants. |
| `WeierstrassP`, `WeierstrassPPrime`, `WeierstrassZeta`, `WeierstrassSigma` | Weierstrass functions. |
| `Complex` | Complex type. Constructors: `NewComplex`, `ComplexFromReal`, `ComplexZero`, `ComplexOne`. |
| `Float` | The type set of `float32` and `float64`. |
| `Version` | The version of this package. |

## Errors

A function that can fail returns a value and an error.
Use `errors.Is` with `ErrInvalidInput`, `ErrUnsupported`, `ErrNoValue` or `ErrNoConvergence` to find the category.
Use `errors.As` with `*InvalidInputError`, `*UnsupportedError`, `*NoValueError` or `*NoConvergenceError` to read the details.
The library keeps no last-error state.

## Accuracy

Go results are not bit-identical to the results of the Rust crate.
The Go tests replay the fixtures of this repository.
Each result stays within the tolerance of its fixture row: `|result - oracle| <= k * eps * scale`.
Here eps is `2^-52` for `float64` and `2^-23` for `float32`.
The scale and k come from the fixture row.
Theta functions of a nome need `|q| <= 0.6`.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`.
The version is the version of the Rust crate.
Version 0 makes no stability promise.
See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/elliptic-modular
- https://github.com/ricemath/ricemath-elliptic-modular/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0.
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
