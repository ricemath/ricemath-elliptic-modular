# Go library

`go/` is a pure Go port of every public function of the Rust crate.
The package is `ellipticmodular`; it uses the standard library only.
It has no runtime dependency on Rust or a C compiler.

## Status

| Part | Scope | Status |
|---|---|---|
| 1 | Module, floating-point types, errors and fixture reader | Done |
| 2 | Complex arithmetic | Done |
| 3 | Complete, incomplete and Carlson elliptic integrals | Done |
| 4 | Nome and inverse | Done |
| 5 | Real and complex Jacobi functions | Done |
| 6 | Theta functions and modular reduction | Done |
| 7 | Eta, Eisenstein series and modular functions | Done |
| 8 | This document, checked examples and README link | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is
`ricemath.com/elliptic-modular`.
Install it from the module proxy:

```sh
go get ricemath.com/elliptic-modular@latest
```

See [go/README.md](../go/README.md) and [go/INSTALL.md](../go/INSTALL.md).

Import it with:

```go
import ellipticmodular "ricemath.com/elliptic-modular"
```

Call `ellipticmodular.Ellipk(0.5)` for `float64`, or
`ellipticmodular.Ellipk(float32(0.5))` for `float32`.
Type inference selects the precision from the input. A function with no input,
such as `ComplexZero`, needs an explicit type argument: `ComplexZero[float64]()`.

## API

The type set `Float` is `~float32 | ~float64`, including user-defined types with
those underlying types. Generic functions and types use `T Float`.
Fallible functions return a value and an `error`; success has a nil error.
`JacobiSnCnDn`, `JacobiSnCnDnAnyM` and `JacobiSnCnDnComplex` return three
values and an error. `ThetaTau` returns an array of four complex values and an error.

The parameter convention is `m = k²`, not the modulus k. Parameters m, n and nomes q
are dimensionless. Real Jacobi u and complex Jacobi z are dimensionless;
amplitudes phi and am and theta arguments z are in radians. Tau is dimensionless
with positive imaginary part. Theta functions of a nome use `q = exp(i pi tau)`
and the principal fourth root for theta1 and theta2; modular series use
`q = exp(2 pi i tau)`. `ThetaTau` retains the continuous phase `exp(i pi tau/4)`.
Theta functions of a nome require `|q| <= 0.6`; `ThetaTau` uses modular transformations.
Weierstrass periods are 1 and tau; z is measured in lattice units.

The following table names all 53 Rust functions and their Go equivalents.
Except where shown, results are dimensionless.

| Rust function | Go function | Result units or form |
|---|---|---|
| `ellipk` | `Ellipk` | Dimensionless |
| `ellipe` | `Ellipe` | Dimensionless |
| `carlson_rf` | `CarlsonRf` | argument^(-1/2) |
| `carlson_rd` | `CarlsonRd` | argument^(-3/2) |
| `carlson_rc` | `CarlsonRc` | argument^(-1/2) |
| `ellipf` | `Ellipf` | Dimensionless |
| `ellipe_incomplete` | `EllipeIncomplete` | Dimensionless |
| `carlson_rj` | `CarlsonRj` | argument^(-3/2) |
| `carlson_rg` | `CarlsonRg` | argument^(1/2) |
| `ellippi` | `Ellippi` | Dimensionless |
| `ellippi_incomplete` | `EllippiIncomplete` | Dimensionless |
| `dedekind_eta` | `DedekindEta` | Dimensionless |
| `eisenstein_e2` | `EisensteinE2` | Dimensionless |
| `jacobi_sn_cn_dn` | `JacobiSnCnDn` | Dimensionless |
| `jacobi_sn` | `JacobiSn` | Dimensionless |
| `jacobi_cn` | `JacobiCn` | Dimensionless |
| `jacobi_dn` | `JacobiDn` | Dimensionless |
| `jacobi_sn_cn_dn_any_m` | `JacobiSnCnDnAnyM` | Dimensionless |
| `jacobi_sn_any_m` | `JacobiSnAnyM` | Dimensionless |
| `jacobi_cn_any_m` | `JacobiCnAnyM` | Dimensionless |
| `jacobi_dn_any_m` | `JacobiDnAnyM` | Dimensionless |
| `jacobi_am` | `JacobiAm` | Radians |
| `jacobi_arcsn` | `JacobiArcsn` | Dimensionless |
| `jacobi_arccn` | `JacobiArccn` | Dimensionless |
| `jacobi_arcdn` | `JacobiArcdn` | Dimensionless |
| `jacobi_epsilon` | `JacobiEpsilon` | Dimensionless |
| `jacobi_zeta` | `JacobiZeta` | Dimensionless |
| `jacobi_sn_cn_dn_complex` | `JacobiSnCnDnComplex` | Dimensionless |
| `jacobi_sn_complex` | `JacobiSnComplex` | Dimensionless |
| `jacobi_cn_complex` | `JacobiCnComplex` | Dimensionless |
| `jacobi_dn_complex` | `JacobiDnComplex` | Dimensionless |
| `eisenstein_e4` | `EisensteinE4` | Dimensionless |
| `eisenstein_e6` | `EisensteinE6` | Dimensionless |
| `modular_discriminant` | `ModularDiscriminant` | Dimensionless |
| `klein_j` | `KleinJ` | Dimensionless |
| `weierstrass_g2` | `WeierstrassG2` | Lattice unit^(-4) |
| `weierstrass_g3` | `WeierstrassG3` | Lattice unit^(-6) |
| `weierstrass_p` | `WeierstrassP` | Lattice unit^(-2) |
| `weierstrass_p_prime` | `WeierstrassPPrime` | Lattice unit^(-3) |
| `weierstrass_zeta` | `WeierstrassZeta` | Lattice unit^(-1) |
| `weierstrass_sigma` | `WeierstrassSigma` | Lattice units |
| `reduce_tau` | `ReduceTau` | `Reduced[T]` |
| `nome` | `Nome` | Dimensionless |
| `parameter_from_nome` | `ParameterFromNome` | Dimensionless |
| `theta1` | `Theta1` | Dimensionless |
| `theta2` | `Theta2` | Dimensionless |
| `theta3` | `Theta3` | Dimensionless |
| `theta4` | `Theta4` | Dimensionless |
| `theta1_prime` | `Theta1Prime` | Per radian |
| `theta2_prime` | `Theta2Prime` | Per radian |
| `theta3_prime` | `Theta3Prime` | Per radian |
| `theta4_prime` | `Theta4Prime` | Per radian |
| `theta_tau` | `ThetaTau` | Array of theta1 through theta4 |

| Rust type or variant | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Supported floating-point type set. |
| `Complex<T>` | `Complex[T]` | Public fields `Re`, `Im` of type T. |
| `Reduced<T>` | `Reduced[T]` | `Tau`, matrix entries `A`, `B`, `C`, `D` (`int64`), and `EtaRoot` (`uint8`). |
| `SnCnDn<T>` | Three return values of `JacobiSnCnDn` | sn, cn, dn of type T. |
| `SnCnDnComplex<T>` | Three return values of `JacobiSnCnDnComplex` | sn, cn, dn of type `Complex[T]`. |
| `Error` | `error` | Standard Go error interface. |
| `Error::InvalidInput` | `InvalidInputError`, `ErrInvalidInput` | Invalid input. |
| `Error::Unsupported` | `UnsupportedError`, `ErrUnsupported` | Valid input beyond the implemented range. |
| `Error::NoValue` | `NoValueError`, `ErrNoValue` | Pole or nonfinite result. |
| `Error::NoConvergence` | `NoConvergenceError`, `ErrNoConvergence` | Iteration limit reached. |

The complex constructors are `NewComplex`, `ComplexFromReal`, `ComplexZero` and
`ComplexOne`, corresponding to Rust `Complex::new`, `from_real`, `zero` and `one`.
Operators `+`, `-`, `*`, `/` and unary `-` become methods `Add`, `Sub`, `Mul`, `Div`
and `Neg`. Other Rust complex methods map as follows:

| Rust method | Go method |
|---|---|
| `conj` | `Conj` |
| `scale` | `Scale` |
| `norm_sqr` | `NormSqr` |
| `abs` | `Abs` |
| `arg` | `Arg` |
| `exp` | `Exp` |
| `ln` | `Ln` |
| `sqrt` | `Sqrt` |
| `is_finite` | `IsFinite` |
| `Reduced::automorphy_factor` | `Reduced.AutomorphyFactor` |

Complex arithmetic returns IEEE values without errors. `Abs` has input units,
`NormSqr` squared input units, and `Arg` radians. `Ln` and `Sqrt` select principal
branches, including signed-zero cut conventions. Exponentials and logarithms
require dimensionless inputs. `Reduced.Tau = (A*tau+B)/(C*tau+D)`; the matrix
has determinant 1. `EtaRoot` is r in `exp(i*pi*r/12)`, with 0 <= r < 24.
`AutomorphyFactor` returns dimensionless `C*tau+D` at the original tau.
The package exposes `Version`; Rust's `THETA_Q_MAX` (0.6) and `REDUCE_MAX_STEPS`
(1000) have no exported Go constant counterparts.

## Curves over a prime field

The functions of the Rust module `curve` are in this package. They use whole numbers, not the type set `Float`. The code is not constant time: do not use it for cryptography. Errors are the usual `InvalidInputError`, `NoValueError` and `NoConvergenceError`.

| Rust function | Go function | Result |
|---|---|---|
| `Curve::new` | `NewCurve` | `Curve`; invalid input when the discriminant is 0 |
| `Curve::discriminant` | `Curve.Discriminant` | `*big.Int` |
| `Curve::coefficients` | `Curve.Coefficients` | `(a, b int64)` |
| `Curve::j_invariant_fraction` | `Curve.JInvariantFraction` | reduced `*big.Int` numerator and denominator |
| `Curve::j_invariant` | `Curve.JInvariant` | `float64` |
| `is_prime` | `IsPrime` | `bool` |
| `CurveFp::new` | `NewCurveFp` | `CurveFp` for a prime 5 <= p < 2^62 |
| `CurveFp::modulus` | `CurveFp.Modulus` | `uint64` |
| `CurveFp::is_on_curve` | `CurveFp.IsOnCurve` | `bool` |
| `CurveFp::neg` | `CurveFp.Neg` | `Point` |
| `CurveFp::add` | `CurveFp.Add` | `Point` |
| `CurveFp::double` | `CurveFp.Double` | `Point` |
| `CurveFp::scalar_mul` | `CurveFp.ScalarMul` | `Point` |
| `point_count_work_len` | `PointCountWorkLen` | `int` |
| `CurveFp::point_count_legendre` | `CurveFp.PointCountLegendre` | `uint64` |
| `CurveFp::point_count` | `CurveFp.PointCount` | `uint64` |
| `CurveFp::point_count_bsgs` | `CurveFp.PointCountBSGS` | `uint64` |
| `frobenius_trace` | `FrobeniusTrace` | `int64` |
| `sato_tate_angle` | `SatoTateAngle` | radians, `float64` |
| `euler_factor` | `EulerFactor` | `float64` |
| `l_coefficients` | `LCoefficients` | fills `out` |
| `l_series` | `LSeries` | `LValue` with `Value` and `TailBound` |
| `l_value_at_1` | `LValueAt1` | `LValue` with `Value` and `TailBound` |

A `Point` is a struct with `X`, `Y` and `Infinite`; `PointInfinity` is the neutral element. The work slice of `PointCount` has `PointCountWorkLen(p)` values; for p up to 4096 it is not used. Index `i` of `ap`, `bad`, `out` and `coeffs` stands for `n = i + 1`. The plain call comes first:

```go
c, _ := NewCurveFp(-16, 16, 5)
n, _ := c.PointCount(nil)
a, _ := FrobeniusTrace(5, n)
fmt.Println(n, a)
```

The output is `8 -2`. It is checked by `ExampleFrobeniusTrace` in `go/curve_test.go`. The tests compare each function with `tests/data/curve.tsv` with the tolerance of the Rust test.

## Errors

Use `errors.Is(err, ellipticmodular.ErrNoValue)` to check a category, including
through wrapped errors. Use `errors.As` with a pointer to a typed error pointer
to read details. The four sentinels and pointer types are:

| Sentinel | Detail type | Fields | Text (matching Rust `Display`) |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `ErrUnsupported` | `*UnsupportedError` | `Name`, `Reason` | `unsupported input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` |
| `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | `no convergence: {reason}` |

Errors carry their own details; the library stores no last-error state.
For example, `Ellipk(1)` returns `NoValueError` with reason `K(1) is infinite`.
Invalid input includes nonfinite inputs and inputs outside a function's domain.
Unsupported denotes valid inputs beyond the implemented range.

## Results and bits

Go functions take the steps of the Rust code. The transcendental functions in
Go's `math` package use different algorithms from Rust's `libm`; Go also computes
these operations for `float32` in `float64`, then rounds back. Results can differ
in the last bits: Go results are not bit-identical to Rust results.

Go tests keep every replayed result within its fixture row's tolerance, using
the same bounds as Rust tests: `|result - oracle| <= k * eps * scale`, where eps
is `2^-52` for float64 and `2^-23` for float32. For complex results the absolute
value is the complex modulus. The scale and k come from each fixture row;
these bounds are not a uniform relative-error guarantee.

Products that feed a sum are written `T(x*y) + z` to force rounding of the product,
so no architecture fuses those operations into an FMA. Intentional fused operations
in modular reduction use `math.FMA`; float32 conversion after a float64 FMA can
double-round. Fixture tolerances cover these differences.

## Tests

Go tests replay `tests/fixtures/values.tsv`, `values_f32.tsv`, `reduce.tsv` and
`reduce_f32.tsv`, with the fixture reader in `go/internal/fixture/`.
Property tests also check identities, inverse pairs, periods and transformations.
Examples are executable Go tests with checked `Output` comments.
`TestDocsGoHoldsTheExample` checks the two marked examples and their output against
this document; `TestDocsGoNamesEveryFunction` checks all 53 function names.

Run the full repository gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps use `GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=`.
They check that there is no `go.sum` or `require` in the library's `go.mod`.
From `go/`, the steps are:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` reads `go/.golangci.yml`. The gate runs `gofumpt -l go` and
`goimports -l go` from the repository root and requires no output. It skips
uninstalled lint tools. The race detector needs a C compiler; without one the
gate runs tests and benchmarks with `CGO_ENABLED=0`, without `-race`.
Cross builds use `CGO_ENABLED=0 go build ./...` for each target below, by setting
`GOOS` and `GOARCH`. They compile the package; they do not execute target tests.

| GOOS | GOARCH |
|---|---|
| linux | arm64 |
| darwin | arm64 |
| windows | amd64 |
| js | wasm |
| linux | s390x (big-endian) |

For example, run `CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...`.
The gate also runs `CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...`.
For just the examples and document checks:

```sh
cd go
go test -race -run 'Example|Docs' -v ./...
```

## Example

The following blocks are the marked bodies of `ExampleEllipk` and `Example_errors`
in [go/example_test.go](../go/example_test.go). Use the imports `fmt`, `errors`
and the package import shown above. Values print to 10 significant digits.
The other three examples demonstrate real Jacobi, complex Jacobi and the nome;
all use the first successful inputs in `values.tsv` (the sn rows for combined calls).
The error example uses its first error row.

```go
k, err := ellipticmodular.Ellipk(0.0)
if err != nil {
	panic(err)
}
fmt.Printf("ellipk: %.10g\n", k)
```

```go
_, err := ellipticmodular.Ellipk(1.0)
fmt.Printf("no value: %t\n", errors.Is(err, ellipticmodular.ErrNoValue))
var detail *ellipticmodular.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
ellipk: 1.570796327
no value: true
reason: K(1) is infinite
error: no value: K(1) is infinite
```

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result bits, no new argument and no new dependency.
A caller who does not need an uncertainty does not see this section.

A measured number is `Measured{Value, StdDev}`. Each real function has a twin with `U` at the end of its
name (for example `EllipkU`, `JacobiSnU`, `CarlsonRfU`, `NomeU`). It takes one `Measured` for each input,
in the order of the plain function, and returns an `Uncertain` with the same `Value` as the plain call
(same bits), the `StdDev`, and a `Warning` field (nil when there is none). The plain call and the uncertain
call side by side:

```go
plain, _ := ellipticmodular.Ellipk(0.5)
r, err := ellipticmodular.EllipkU(ellipticmodular.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.10g\n", plain)
fmt.Printf("uncertain: %.10g +/- %.4g\n", r.Value, r.StdDev)
```

```text
plain: 1.854074677
uncertain: 1.854074677 +/- 0.008472
```

- The `Propagate` form (for example `EllipkPropagate`) takes slices of values and standard deviations and an
  optional correlation matrix (`nil` is the identity). It also returns the gradient.
- `StdDev` 0 is an exact input. `StdDev` that is negative, infinite or NaN gives a `*BadStdDevError` that names the input.
- When the nominal value plus or minus 2 standard deviations leaves the range of an input, the result is complete,
  `err` is nil, `Warning` names the input and `String` shows `near_limit`.
- An output that has no uncertain value (a jump at a seam, or an infinite slope) has NaN and the reason in `Err`
  (`*UnavailableError`). A function with one output returns that error.
- Functions that take a Complex number and `ReduceTau` have no `U` form: this library has real inputs only for
  uncertainty. See [uncertainty-scope.md](uncertainty-scope.md).
- `go/testdata/uncertain_reference.tsv` is a copy of `tests/data/uncertain_reference.tsv`; a test checks that
  the copies are equal.

## cgo package

The optional package `ellipticmodularcgo` imports as
`ricemath.com/elliptic-modular/cgo`.
It returns Rust results through the C library, using the same complex and
reduction types and typed errors as the pure Go package. Build the static
library from the repository root first:

```sh
cargo build --release -p ricemath-elliptic-modular-capi
```

Enable cgo and use a C compiler on the native host. Functions use float64;
append `F32` for float32, for example `EllipkF32(float32(0.5))`.
`Complex`, `ComplexF32`, `Reduced` and `ReducedF32` are aliases of the pure Go
types. The package covers every mathematical entry point in the current C
header. EisensteinE2, Theta1Prime through Theta4Prime, ThetaTau,
WeierstrassZeta and WeierstrassSigma remain available in pure Go only.
With `CGO_ENABLED=0`, only the package documentation builds.
The specified static link flags target hosts with `dl`, `pthread` and `m`.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/` on an
Intel Xeon E5-2650 v4 CPU gave the following measurements. Each benchmark uses
the first successful fixture input. These single-iteration measurements include
cold-call overhead and are observations, not stable throughput guarantees.

| Benchmark | ns/op |
|---|---:|
| BenchmarkEisensteinE4Go | 17036 |
| BenchmarkEisensteinE4Cgo | 34893 |
| BenchmarkEllipkGo | 1183 |
| BenchmarkEllipkCgo | 14917 |

Choose the pure Go package by default for portable builds without Rust or a C
compiler. Choose cgo when results must have the Rust implementation's bits;
measure representative inputs before choosing it for performance.
The agreement test found equal bits on 988 of 1492 successful float64 fixture
rows and 1264 of 1384 float32 rows; both implementations met every row's oracle
bound and their mutual bound of twice that tolerance.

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
