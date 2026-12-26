# Use numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

A measured number has a value and a standard deviation. Give each input as a pair `(value, std_dev)` and the library gives the result as a pair too. The plain call stays as it is. Real inputs only: the functions that take a Complex number and `reduce_tau` are not in scope (see [the scope page](../uncertainty-scope.md)).

## When to use it

Use it when an input is a measurement, for example a length with a tolerance, and you want the tolerance of the result. To change a plain call into an uncertain call, replace each input by one measured number `(value, std_dev)`, in the order of the plain function. The `value` of the result has the same bits as the plain result.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type and its speed. There is no new argument. You install nothing more. If you never use an uncertain number, you never see this feature.

## What `std_dev` means

`std_dev` is one standard deviation of the input. It has the unit of the input. For a temperature it is a difference. A `std_dev` of 0 is an exact input. When all inputs are exact, the `std_dev` of the result is 0. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

The result has this variance, where `g` are the partial derivatives of the output, `u` the standard deviations of the inputs and `r` the correlation matrix:

    variance = sum over i and j of g[i] * g[j] * u[i] * u[j] * r[i][j]

When you give no correlation, `r` is the identity matrix: the inputs are independent.

## One worked example in each language

All examples compute K(m) at m = 0.5 with `std_dev` 0.01. Each language prints the same value and the same `std_dev`.

### Rust

| Plain call | Uncertain call |
|---|---|
| `let k = ellipk(0.5_f64)?;` | `let r = ellipk_u(Measured::new(0.5_f64, 0.01)?)?;` |

```rust
let k = ellipk(0.5_f64)?;
let r = ellipk_u(Measured::new(0.5_f64, 0.01)?)?;
```

The Rust output below is from the checks of the gate: the line with a warning is for `m = 0.99` with `std_dev` 0.01, and the last line is an exact input.

<!-- expected output of let r = ellipk_u(Measured::new(0.5_f64, 0.01)?)?; -->
```text
1.8540746773013717
1.8540746773013717 +/- 0.00847213084793979
3.6956373629898738 +/- 0.49446321787642633 (warning: near_limit: m)
1.8540746773013717 +/- 0
```

### Python

| Plain call | Uncertain call |
|---|---|
| `k = em.ellipk(0.5)` | `r = em.ellipk(Uncertain(0.5, 0.01))` |

```python
k = em.ellipk(0.5)
r = em.ellipk(Uncertain(0.5, 0.01))
```

`Uncertain` is any object with the attributes `nominal` and `std_dev`. A correlation stays when your objects keep it.

<!-- expected output of r = em.ellipk(Uncertain(0.5, 0.01)) -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### R

| Plain call | Uncertain call |
|---|---|
| `k <- ellipk(0.5)` | `r <- ellipk(uncertain_m)  # uncertain_m has class uncertain, nominal 0.5, std_dev 0.01` |

```r
k <- ellipk(0.5)
r <- ellipk(uncertain_m)  # uncertain_m has class uncertain, nominal 0.5, std_dev 0.01
```

A correlation stays when the class keeps it.

<!-- expected output of r <- ellipk(uncertain_m)  # uncertain_m has class uncertain, nominal 0.5, std_dev 0.01 -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### JavaScript

| Plain call | Uncertain call |
|---|---|
| `const k = lib.f64.ellipk(0.5);` | `const r = lib.f64.ellipk({value: 0.5, stdDev: 0.01});` |

```js
const k = lib.f64.ellipk(0.5);
const r = lib.f64.ellipk({value: 0.5, stdDev: 0.01});
```

The inputs count as independent. Where they are not, use `r.gradient` with your own correlation.

<!-- expected output of const r = lib.f64.ellipk({value: 0.5, stdDev: 0.01}); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### Perl

| Plain call | Uncertain call |
|---|---|
| `my $k = ellipk(0.5);` | `my $r = ellipk({ value => 0.5, std_dev => 0.01 });` |

```perl
my $k = ellipk(0.5);
my $r = ellipk({ value => 0.5, std_dev => 0.01 });
```

The inputs count as independent. Where they are not, use `$r->{gradient}` with your own correlation.

<!-- expected output of my $r = ellipk({ value => 0.5, std_dev => 0.01 }); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### MATLAB and Octave

| Plain call | Uncertain call |
|---|---|
| `k = ricemath.ellipticmodular.ellipk(0.5);` | `r = ricemath.ellipticmodular.ellipk(struct('value', 0.5, 'std_dev', 0.01));` |

```matlab
k = ricemath.ellipticmodular.ellipk(0.5);
r = ricemath.ellipticmodular.ellipk(struct('value', 0.5, 'std_dev', 0.01));
```

The inputs count as independent. Where they are not, use `r.gradient` with your own correlation.

<!-- expected output of r = ricemath.ellipticmodular.ellipk(struct('value', 0.5, 'std_dev', 0.01)); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### Go

| Plain call | Uncertain call |
|---|---|
| `k, err := ellipticmodular.Ellipk(0.5)` | `r, err := ellipticmodular.EllipkU(ellipticmodular.Measured[float64]{Value: 0.5, StdDev: 0.01})` |

```go
k, err := ellipticmodular.Ellipk(0.5)
r, err := ellipticmodular.EllipkU(ellipticmodular.Measured[float64]{Value: 0.5, StdDev: 0.01})
```

<!-- expected output of r, err := ellipticmodular.EllipkU(ellipticmodular.Measured[float64]{Value: 0.5, StdDev: 0.01}) -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### C# and .NET

| Plain call | Uncertain call |
|---|---|
| `double k = Elliptic.Ellipk(0.5);` | `Uncertain r = Elliptic.Ellipk(new Measured(0.5, 0.01));` |

```csharp
double k = Elliptic.Ellipk(0.5);
Uncertain r = Elliptic.Ellipk(new Measured(0.5, 0.01));
```

<!-- expected output of Uncertain r = Elliptic.Ellipk(new Measured(0.5, 0.01)); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### Java

| Plain call | Uncertain call |
|---|---|
| `double k = Elliptic.ellipk(0.5);` | `MeasuredResult r = Elliptic.ellipk(new Measured(0.5, 0.01));` |

```java
double k = Elliptic.ellipk(0.5);
MeasuredResult r = Elliptic.ellipk(new Measured(0.5, 0.01));
```

<!-- expected output of MeasuredResult r = Elliptic.ellipk(new Measured(0.5, 0.01)); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### Fortran

| Plain call | Uncertain call |
|---|---|
| `call ellipk(0.5_dp, k, status)` | `call ellipk(measured(0.5_dp, 0.01_dp), r, status)` |

```fortran
call ellipk(0.5_dp, k, status)
call ellipk(measured(0.5_dp, 0.01_dp), r, status)
```

Read `r%value`, `r%std_dev` and `r%note`.

<!-- expected output of call ellipk(measured(0.5_dp, 0.01_dp), r, status) -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### Ada

| Plain call | Uncertain call |
|---|---|
| `Plain : constant Integrals.Result := Integrals.Ellipk (0.5);` | `Meas : constant Uncertain.Output := Uncertain.Ellipk ((Value => 0.5, Std_Dev => 0.01));` |

```ada
Plain : constant Integrals.Result := Integrals.Ellipk (0.5);
Meas : constant Uncertain.Output := Uncertain.Ellipk ((Value => 0.5, Std_Dev => 0.01));
```

Read `Uncertain.Value (Meas)`, `Uncertain.Std_Dev (Meas)` and `Note (Meas)`.

<!-- expected output of Meas : constant Uncertain.Output := Uncertain.Ellipk ((Value => 0.5, Std_Dev => 0.01)); -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### COBOL

| Plain call | Uncertain call |
|---|---|
| `CALL STATIC "rm_elliptic_ellipk" USING BY VALUE ... (plain call)` | `CALL STATIC "rm_elliptic_ellipk_propagate" USING RM-VALUES-U RM-STD-DEVS-U RM-CORR-U ...` |

```cobol
CALL STATIC "rm_elliptic_ellipk" USING BY VALUE ... (plain call)
CALL STATIC "rm_elliptic_ellipk_propagate" USING RM-VALUES-U RM-STD-DEVS-U RM-CORR-U ...
```

COBOL has no overloads, so the uncertain call has its own name. See `cobol/examples/uncertain.cob` for the whole call.

<!-- expected output of CALL STATIC "rm_elliptic_ellipk_propagate" USING RM-VALUES-U RM-STD-DEVS-U RM-CORR-U ... -->
```text
value 1.8540746773013717
std_dev 0.00847213084793979
```

### C

| Plain call | Uncertain call |
|---|---|
| `int32_t code = rm_elliptic_ellipk(0.5, &plain, NULL);` | `int32_t code = rm_elliptic_ellipk_u((rm_measured){0.5, 0.01}, &out, NULL);` |

```c
int32_t code = rm_elliptic_ellipk(0.5, &plain, NULL);
int32_t code = rm_elliptic_ellipk_u((rm_measured){0.5, 0.01}, &out, NULL);
```

Read `out.value`, `out.std_dev` and `out.note`.

<!-- expected output of int32_t code = rm_elliptic_ellipk_u((rm_measured){0.5, 0.01}, &out, NULL); -->
```text
K = 1.854074677, std_dev = 0.00847213, note = 0
```

### Excel

| Plain call | Uncertain call |
|---|---|
| `=ELLIPTIC.ELLIPK(0.5)` | `=ELLIPTIC.ELLIPK_U(0.5,0.01)` |

```text
=ELLIPTIC.ELLIPK(0.5)
=ELLIPTIC.ELLIPK_U(0.5,0.01)
```

The `_U` function fills the cells next to it: value, standard deviation and a note.

<!-- expected output of =ELLIPTIC.ELLIPK_U(0.5,0.01) -->
```text
1.85407467730  0.00847213085  (empty note)
```

## A warning: near_limit

The warning `near_limit` says that the nominal value plus or minus 2 standard deviations of an input leaves the range of that input. The full result is still returned, with a warning that names the input. It is not a failure. Rust shows it in the printed result (see the `m = 0.99` line above); Python raises `NearLimitWarning`; R signals a warning of class `near_limit`; JavaScript lists it in `warnings` and calls `console.warn`; Perl calls `carp` and lists it in `warnings`; MATLAB uses `warning` with the identifier `ricemath:ellipticmodular:near_limit`; Go sets the field `Warning`; C#, Java and Fortran give it in `Warnings` or `note`; Ada, COBOL, C and Excel give it in the note. A nominal value outside the range is an error, as in the plain call.

## A corner: the larger +/-

A corner is a place where the formula changes and the output has only a small step (at most 0.01 of `std_dev`). Near a corner you get the result with the `near_limit` warning, and `std_dev` is the larger value: `std_dev = u + s`, where `s` is the size of the step.

## An output that is unavailable

At a jump (the step is larger) the output has no uncertain value. The result names the reason, and the other outputs of the same call are normal. For a function with one output, or no output left, the call gives an error. What to do: move the nominal value away from the jump, or reduce `std_dev`, or use the plain call for the nominal value.

## Correlated inputs

When two inputs depend on each other, give the correlation matrix to the propagate form of the function (the function name with the ending `_propagate`) or use objects that keep the correlation (Python, R). JavaScript, Perl and MATLAB count the inputs as independent: use the `gradient` of the result and your own correlation.

## The method is first order

The `std_dev` of the result uses the first derivatives of the function at the nominal value. It is exact for a function that is linear over a few `std_dev`. When the function bends strongly there, or `std_dev` is large, the real spread differs from the result.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
