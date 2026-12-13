# @ricemath/elliptic-modular, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works with `f32` and `f64` numbers, and it needs no extra memory.

This package gives these functions to JavaScript and TypeScript.
It runs the library as a WebAssembly module (a small program that Node and browsers run at near native speed).
The package has no other dependency.

## Install

```sh
npm install @ricemath/elliptic-modular
```

- Supported versions: Node 22 or later, and any current browser that runs WebAssembly.
- Supported platforms: all of them. The module gives the same numbers on every platform.
- The package is an ES module only. It has TypeScript types in `elliptic-modular.d.ts`.
- Import line:

```js
import {load, EllipticModularError, STATUS} from "@ricemath/elliptic-modular";
```

## Quick start

Node: load the module once, then call the functions.

```js
import {load, EllipticModularError} from "@ricemath/elliptic-modular";

const m = await load();
console.log("ellipk:", m.f64.ellipk(0.5));
// > ellipk: 1.8540746773013717
console.log("nome:", m.f64.nome(0.5));
// > nome: 0.04321391826377225
try {
  m.f64.ellipk(2);
} catch (error) {
  if (!(error instanceof EllipticModularError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input}`);
  // > error: status=257 code=invalid_input input=m
}
```

Browser: call `load()` with no argument.
It fetches `elliptic-modular.wasm` from the folder of `elliptic-modular.js`.
A bundler can move the .wasm file.
Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import {load} from "@ricemath/elliptic-modular";

const bytes = await (await fetch("/assets/elliptic-modular.wasm")).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.ellipk(0.5));
```

`load(source)` accepts an `ArrayBuffer`, a typed array, a `DataView` or a `WebAssembly.Module`.

## Functions

`load()` returns an object with the members `f64` and `f32`.
`f64` computes in double precision.
`f32` computes in single precision.
Both have the same functions.
Each function name is a member of `Functions` in `elliptic-modular.d.ts`.
The call `m.f64.call(name, args)` calls a module function by its name and returns an array of numbers.
The package also exports `STATUS` (the status codes) and `EllipticModularError`.

Words to know:

- **Parameter `m`:** A number that sets the shape of an ellipse or of a pendulum swing. Most functions need `m` from 0 to 1.
- **Elliptic integral:** A number that measures the length of an arc of an ellipse.
- **Jacobi function:** A function like sine or cosine, but for an ellipse. The names are sn, cn and dn.
- **Amplitude:** The angle, in radians, that goes with a Jacobi function.
- **Complex number:** A number with two parts: a real part and an imaginary part.
- **Nome `q`:** A small number that goes with `m`. Theta functions take it as input.
- **Theta function:** A sum of many terms that repeats in two ways. It is the base of the Jacobi functions.
- **`tau`:** A complex number with an imaginary part above 0. Modular functions take it as input.
- **Modular function:** A function of `tau` that stays the same, or changes in a known way, when `tau` moves by a modular step.
- **Fundamental domain:** A small region of the upper half plane. Each `tau` has a partner point there.
- **Dedekind eta:** A function of `tau` that is the base of the discriminant.
- **Eisenstein series:** A sum over a lattice (a grid of points). E4 and E6 are the two that this library gives.
- **Discriminant:** A number that is zero only when a lattice is not valid. It is not zero in the upper half plane.
- **Klein j-invariant:** A number that tells the shape of a lattice. Two lattices of the same shape have the same j.
- **Radian:** A unit of angle. A half turn is pi radians.
- **AGM:** The arithmetic-geometric mean: a way to find a number by averaging two numbers again and again.

| Function | Inputs |
| --- | --- |
| [`ellipk`](#ellipk) | m |
| [`ellipe`](#ellipe) | m |
| [`ellipf`](#ellipf) | phi, m |
| [`ellipeIncomplete`](#ellipeincomplete) | phi, m |
| [`ellippi`](#ellippi) | n, m |
| [`ellippiIncomplete`](#ellippiincomplete) | n, phi, m |
| [`carlsonRf`](#carlsonrf) | x, y, z |
| [`carlsonRd`](#carlsonrd) | x, y, z |
| [`carlsonRg`](#carlsonrg) | x, y, z |
| [`carlsonRc`](#carlsonrc) | x, y |
| [`carlsonRj`](#carlsonrj) | x, y, z, p |
| [`nome`](#nome) | m |
| [`parameterFromNome`](#parameterfromnome) | q |
| [`jacobiSnCnDn`](#jacobisncndn) | u, m |
| [`jacobiSn`](#jacobisn) | u, m |
| [`jacobiCn`](#jacobicn) | u, m |
| [`jacobiDn`](#jacobidn) | u, m |
| [`jacobiAm`](#jacobiam) | u, m |
| [`jacobiSnCnDnAnyM`](#jacobisncndnanym) | u, m |
| [`jacobiSnAnyM`](#jacobisnanym) | u, m |
| [`jacobiCnAnyM`](#jacobicnanym) | u, m |
| [`jacobiDnAnyM`](#jacobidnanym) | u, m |
| [`jacobiSnCnDnComplex`](#jacobisncndncomplex) | zRe, zIm, m |
| [`jacobiSnComplex`](#jacobisncomplex) | zRe, zIm, m |
| [`jacobiCnComplex`](#jacobicncomplex) | zRe, zIm, m |
| [`jacobiDnComplex`](#jacobidncomplex) | zRe, zIm, m |
| [`jacobiArcsn`](#jacobiarcsn) | x, m |
| [`jacobiArccn`](#jacobiarccn) | x, m |
| [`jacobiArcdn`](#jacobiarcdn) | x, m |
| [`jacobiEpsilon`](#jacobiepsilon) | u, m |
| [`jacobiZeta`](#jacobizeta) | u, m |
| [`theta1`](#theta1) | zRe, zIm, qRe, qIm |
| [`theta2`](#theta2) | zRe, zIm, qRe, qIm |
| [`theta3`](#theta3) | zRe, zIm, qRe, qIm |
| [`theta4`](#theta4) | zRe, zIm, qRe, qIm |
| [`theta1Prime`](#theta1prime) | zRe, zIm, qRe, qIm |
| [`theta2Prime`](#theta2prime) | zRe, zIm, qRe, qIm |
| [`theta3Prime`](#theta3prime) | zRe, zIm, qRe, qIm |
| [`theta4Prime`](#theta4prime) | zRe, zIm, qRe, qIm |
| [`thetaTau`](#thetatau) | zRe, zIm, tauRe, tauIm |
| [`dedekindEta`](#dedekindeta) | tauRe, tauIm |
| [`eisensteinE4`](#eisensteine4) | tauRe, tauIm |
| [`eisensteinE6`](#eisensteine6) | tauRe, tauIm |
| [`modularDiscriminant`](#modulardiscriminant) | tauRe, tauIm |
| [`kleinJ`](#kleinj) | tauRe, tauIm |
| [`eisensteinE2`](#eisensteine2) | tauRe, tauIm |
| [`weierstrassG2`](#weierstrassg2) | tauRe, tauIm |
| [`weierstrassG3`](#weierstrassg3) | tauRe, tauIm |
| [`weierstrassP`](#weierstrassp) | zRe, zIm, tauRe, tauIm |
| [`weierstrassPPrime`](#weierstrasspprime) | zRe, zIm, tauRe, tauIm |
| [`weierstrassZeta`](#weierstrasszeta) | zRe, zIm, tauRe, tauIm |
| [`weierstrassSigma`](#weierstrasssigma) | zRe, zIm, tauRe, tauIm |
| [`reduceTau`](#reducetau) | tauRe, tauIm |
| [`automorphyFactor`](#automorphyfactor) | (reserved) |

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `m.f64.ellipk(m)`. Single precision: `m.f32.ellipk(m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The parameter m. | finite, at most 1 |

- **Result:** `number`. A real number greater than 0. It is pi/2 when `m` is 0.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.ellipk(0.5));
```

```text
1.8540746773013717
```

- **Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

- **Call:** `m.f64.ellipe(m)`. Single precision: `m.f32.ellipe(m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The parameter m. | finite, at most 1 |

- **Result:** `number`. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `m` is not finite or is more than 1. It can fail when the iteration does not settle.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.ellipe(0.5));
```

```text
1.3506438810476753
```

- **Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `ellipf`

**In plain words:** Gives the incomplete elliptic integral of the first kind, F, up to the angle `phi`. You need it when a swing or an arc stops before the full quarter.

- **Call:** `m.f64.ellipf(phi, m)`. Single precision: `m.f32.ellipf(phi, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | `number` | radian | The amplitude angle. | any finite number |
| `m` | `number` | none | The parameter m. | finite, at most 1 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `phi` or `m`: a value is not finite, or `m` is more than 1. Give a finite `phi` and a finite `m` of 1 or less.
- **Example:**

```js
console.log(m.f64.ellipf(0.5, 0.5));
```

```text
0.5104671356280048
```

- **Method:** It writes F as a Carlson integral (the Carlson symmetric form RF).

### `ellipeIncomplete`

**In plain words:** Gives the incomplete elliptic integral of the second kind, E, up to the angle `phi`. You need it for the length of a part of an ellipse arc.

- **Call:** `m.f64.ellipeIncomplete(phi, m)`. Single precision: `m.f32.ellipeIncomplete(phi, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | `number` | radian | The amplitude angle. | any finite number |
| `m` | `number` | none | The parameter m. | finite, at most 1 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `phi` or `m`: a value is not finite, or `m` is more than 1. Give a finite `phi` and a finite `m` of 1 or less.
- **Example:**

```js
console.log(m.f64.ellipeIncomplete(0.5, 0.5));
```

```text
0.48991095979251725
```

- **Method:** It writes E as a sum of Carlson integrals (RF and RD).

### `ellippi`

**In plain words:** Gives the complete elliptic integral of the third kind, Pi. You need it when a formula has a term with the characteristic `n`.

- **Call:** `m.f64.ellippi(n, m)`. Single precision: `m.f32.ellippi(n, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | none | The characteristic n. | finite, less than 1 |
| `m` | `number` | none | The parameter m. | finite, less than 1 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `n` or `m`: a value is not finite, or it is 1 or more. Give `n` and `m` that are finite and less than 1.
- **Example:**

```js
console.log(m.f64.ellippi(0.3, 0.5));
```

```text
2.2503768219439464
```

- **Method:** It writes Pi as a sum of Carlson integrals (RF and RJ).

### `ellippiIncomplete`

**In plain words:** Gives the incomplete elliptic integral of the third kind, Pi, up to the angle `phi`. You need it when a formula has the characteristic `n` and a part of an arc.

- **Call:** `m.f64.ellippiIncomplete(n, phi, m)`. Single precision: `m.f32.ellippiIncomplete(n, phi, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | none | The characteristic n. | finite, less than 1 |
| `phi` | `number` | radian | The amplitude angle. | any finite number |
| `m` | `number` | none | The parameter m. | finite, at most 1 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `n`, `phi` or `m`: a value is not finite, `n` is 1 or more, or `m` is more than 1. Correct the named argument.
- **Example:**

```js
console.log(m.f64.ellippiIncomplete(0.3, 0.5, 0.5));
```

```text
0.5233498150899466
```

- **Method:** It writes Pi as a sum of Carlson integrals (RF and RJ).

### `carlsonRf`

**In plain words:** Gives the Carlson symmetric integral of the first kind, RF. You need it as a base to build other elliptic integrals.

- **Call:** `m.f64.carlsonRf(x, y, z)`. Single precision: `m.f32.carlsonRf(x, y, z)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | Carlson argument x. | finite, 0 or more |
| `y` | `number` | none | Carlson argument y. | finite, 0 or more |
| `z` | `number` | none | Carlson argument z. | finite, 0 or more |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x`, `y` or `z`: the value is not finite or is less than 0. Give finite values of 0 or more.
- **Example:**

```js
console.log(m.f64.carlsonRf(1, 2, 3));
```

```text
0.7269459354689083
```

- **Method:** It uses the duplication method: a repeated step that brings x, y and z close to each other.

### `carlsonRd`

**In plain words:** Gives the Carlson symmetric integral of the second kind, RD. You need it as a base to build other elliptic integrals.

- **Call:** `m.f64.carlsonRd(x, y, z)`. Single precision: `m.f32.carlsonRd(x, y, z)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | Carlson argument x. | finite, 0 or more |
| `y` | `number` | none | Carlson argument y. | finite, 0 or more |
| `z` | `number` | none | Carlson argument z. | finite, 0 or more |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x`, `y` or `z`: the value is not finite or is less than 0, or `z` is 0. Give finite values of 0 or more.
- **Example:**

```js
console.log(m.f64.carlsonRd(1, 2, 3));
```

```text
0.29046028102899063
```

- **Method:** It uses the duplication method: a repeated step that brings x, y and z close to each other.

### `carlsonRg`

**In plain words:** Gives the Carlson symmetric integral RG. You need it as a base to build other elliptic integrals.

- **Call:** `m.f64.carlsonRg(x, y, z)`. Single precision: `m.f32.carlsonRg(x, y, z)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | Carlson argument x. | finite, 0 or more |
| `y` | `number` | none | Carlson argument y. | finite, 0 or more |
| `z` | `number` | none | Carlson argument z. | finite, 0 or more |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x`, `y` or `z`: the value is not finite or is less than 0. Give finite values of 0 or more.
- **Example:**

```js
console.log(m.f64.carlsonRg(1, 2, 3));
```

```text
1.4018470999908952
```

- **Method:** It writes RG with RF, RD and a square root term.

### `carlsonRc`

**In plain words:** Gives the degenerate Carlson integral RC. You need it for inverse circular and hyperbolic functions in elliptic formulas.

- **Call:** `m.f64.carlsonRc(x, y)`. Single precision: `m.f32.carlsonRc(x, y)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | Carlson argument x. | finite, 0 or more |
| `y` | `number` | none | Carlson argument y. | finite, greater than 0 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x` or `y`: the value is not finite, `x` is less than 0, or `y` is 0 or less. Correct the named argument.
- **Example:**

```js
console.log(m.f64.carlsonRc(1, 2));
```

```text
0.7853981633974483
```

- **Method:** It uses the duplication method: a repeated step that brings x and y close to each other.

### `carlsonRj`

**In plain words:** Gives the Carlson symmetric integral of the third kind, RJ. You need it as a base for the elliptic integral of the third kind.

- **Call:** `m.f64.carlsonRj(x, y, z, p)`. Single precision: `m.f32.carlsonRj(x, y, z, p)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | Carlson argument x. | finite, 0 or more |
| `y` | `number` | none | Carlson argument y. | finite, 0 or more |
| `z` | `number` | none | Carlson argument z. | finite, 0 or more |
| `p` | `number` | none | Carlson argument p. | finite, greater than 0 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x`, `y`, `z` or `p`: the value is not finite, is less than 0, or `p` is 0. A very large input can also give `invalid_input` or `no_convergence`. Use moderate, finite values.
- **Example:**

```js
console.log(m.f64.carlsonRj(1, 2, 3, 4));
```

```text
0.2398480997495677
```

- **Method:** It uses the duplication method with a helper RC integral.

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

- **Call:** `m.f64.nome(m)`. Single precision: `m.f32.nome(m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `m` is not a number from 0 to 1.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.nome(0.5));
```

```text
0.04321391826377225
```

- **Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `parameterFromNome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

- **Call:** `m.f64.parameterFromNome(q)`. Single precision: `m.f32.parameterFromNome(q)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | none | The nome q. | 0 to 1, both included |

- **Result:** `number`. A real number `m` from 0 to 1.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `q` is not a number from 0 to 1. It can fail when the iteration does not settle.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.parameterFromNome(0.1));
```

```text
0.8024032982175765
```

- **Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `jacobiSnCnDn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

- **Call:** `m.f64.jacobiSnCnDn(u, m)`. Single precision: `m.f32.jacobiSnCnDn(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `SnCnDn`. An object with three fields: `sn`, `cn` and `dn`. Each is a `number`. Three real numbers: sn, cn and dn.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiSnCnDn(0.5, 0.5));
```

```text
{
  sn: 0.47075047365565736,
  cn: 0.8822663948904402,
  dn: 0.9429724257773857
}
```

- **Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `jacobiSn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

- **Call:** `m.f64.jacobiSn(u, m)`. Single precision: `m.f32.jacobiSn(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number from -1 to 1.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `u` is not finite. `m` is not a number from 0 to 1.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiSn(0.5, 0.5));
```

```text
0.47075047365565736
```

- **Method:** It uses the descending Landen transformation.

### `jacobiCn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

- **Call:** `m.f64.jacobiCn(u, m)`. Single precision: `m.f32.jacobiCn(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number from -1 to 1.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `u` is not finite. `m` is not a number from 0 to 1.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiCn(0.5, 0.5));
```

```text
0.8822663948904402
```

- **Method:** It uses the descending Landen transformation.

### `jacobiDn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

- **Call:** `m.f64.jacobiDn(u, m)`. Single precision: `m.f32.jacobiDn(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number. It is never less than the square root of 1 - `m`.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `u` is not finite. `m` is not a number from 0 to 1.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiDn(0.5, 0.5));
```

```text
0.9429724257773857
```

- **Method:** It uses the descending Landen transformation.

### `jacobiAm`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

- **Call:** `m.f64.jacobiAm(u, m)`. Single precision: `m.f32.jacobiAm(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number in radians. It is the amplitude, the angle whose sine is sn.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `u` is not finite. `m` is not a number from 0 to 1.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiAm(0.5, 0.5));
```

```text
0.49014120541425504
```

- **Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `jacobiSnCnDnAnyM`

**In plain words:** Gives the three Jacobi values for one input and any real parameter `m`, in one call. You need it when `m` can be outside 0 to 1.

- **Call:** `m.f64.jacobiSnCnDnAnyM(u, m)`. Single precision: `m.f32.jacobiSnCnDnAnyM(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | any finite number |

- **Result:** `SnCnDn`. An object with three fields: `sn`, `cn` and `dn`. Each is a `number`. Three real numbers: sn, cn and dn.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite. Give finite numbers.
- **Example:**

```js
console.log(m.f64.jacobiSnCnDnAnyM(0.5, 2));
```

```text
{
  sn: 0.4449849631683639,
  cn: 0.8955380408190653,
  dn: 0.7771594206519662
}
```

- **Method:** It maps `m` to the range 0 to 1 with a standard parameter change, then uses the descending Landen transformation.

### `jacobiSnAnyM`

**In plain words:** Tells you the Jacobi value sn for any real parameter `m`. You need it when `m` can be outside 0 to 1.

- **Call:** `m.f64.jacobiSnAnyM(u, m)`. Single precision: `m.f32.jacobiSnAnyM(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | any finite number |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite. Give finite numbers.
- **Example:**

```js
console.log(m.f64.jacobiSnAnyM(0.5, 2));
```

```text
0.4449849631683639
```

- **Method:** It maps `m` to the range 0 to 1 with a standard parameter change, then uses the descending Landen transformation.

### `jacobiCnAnyM`

**In plain words:** Tells you the Jacobi value cn for any real parameter `m`. You need it when `m` can be outside 0 to 1.

- **Call:** `m.f64.jacobiCnAnyM(u, m)`. Single precision: `m.f32.jacobiCnAnyM(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | any finite number |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite. Give finite numbers.
- **Example:**

```js
console.log(m.f64.jacobiCnAnyM(0.5, 2));
```

```text
0.8955380408190653
```

- **Method:** It maps `m` to the range 0 to 1 with a standard parameter change, then uses the descending Landen transformation.

### `jacobiDnAnyM`

**In plain words:** Tells you the Jacobi value dn for any real parameter `m`. You need it when `m` can be outside 0 to 1.

- **Call:** `m.f64.jacobiDnAnyM(u, m)`. Single precision: `m.f32.jacobiDnAnyM(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | any finite number |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite. Give finite numbers.
- **Example:**

```js
console.log(m.f64.jacobiDnAnyM(0.5, 2));
```

```text
0.7771594206519662
```

- **Method:** It maps `m` to the range 0 to 1 with a standard parameter change, then uses the descending Landen transformation.

### `jacobiSnCnDnComplex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

- **Call:** `m.f64.jacobiSnCnDnComplex(zRe, zIm, m)`. Single precision: `m.f32.jacobiSnCnDnComplex(zRe, zIm, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `SnCnDnComplex`. An object with three fields: `sn`, `cn` and `dn`. Each is a `Complex` (`re` and `im`). Three complex numbers: sn, cn and dn.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiSnCnDnComplex(0.5, 0.2, 0.5));
```

```text
{
  sn: { re: 0.482952241480145, im: 0.16731636561447036 },
  cn: { re: 0.8960382521377017, im: -0.0901812100287453 },
  dn: { re: 0.9482570076495501, im: -0.04260754898617292 }
}
```

- **Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `jacobiSnComplex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

- **Call:** `m.f64.jacobiSnComplex(zRe, zIm, m)`. Single precision: `m.f32.jacobiSnComplex(zRe, zIm, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiSnComplex(0.5, 0.2, 0.5));
```

```text
{ re: 0.482952241480145, im: 0.16731636561447036 }
```

- **Method:** It takes sn from the joined complex values.

### `jacobiCnComplex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

- **Call:** `m.f64.jacobiCnComplex(zRe, zIm, m)`. Single precision: `m.f32.jacobiCnComplex(zRe, zIm, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiCnComplex(0.5, 0.2, 0.5));
```

```text
{ re: 0.8960382521377017, im: -0.0901812100287453 }
```

- **Method:** It takes cn from the joined complex values.

### `jacobiDnComplex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

- **Call:** `m.f64.jacobiDnComplex(zRe, zIm, m)`. Single precision: `m.f32.jacobiDnComplex(zRe, zIm, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.jacobiDnComplex(0.5, 0.2, 0.5));
```

```text
{ re: 0.9482570076495501, im: -0.04260754898617292 }
```

- **Method:** It takes dn from the joined complex values.

### `jacobiArcsn`

**In plain words:** Gives the argument `u` for which the Jacobi function sn has the value `x`. You need it to undo a call of jacobiSn.

- **Call:** `m.f64.jacobiArcsn(x, m)`. Single precision: `m.f32.jacobiArcsn(x, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | The value of sn. | -1 to 1 |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x` or `m`: the value is not finite or is outside the limit in the table. Give `x` and `m` inside the limits.
- **Example:**

```js
console.log(m.f64.jacobiArcsn(0.5, 0.5));
```

```text
0.5356227328054033
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobiArccn`

**In plain words:** Gives the argument `u` for which the Jacobi function cn has the value `x`. You need it to undo a call of jacobiCn.

- **Call:** `m.f64.jacobiArccn(x, m)`. Single precision: `m.f32.jacobiArccn(x, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | The value of cn. | -1 to 1 |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x` or `m`: the value is not finite or is outside the limit in the table. Give `x` and `m` inside the limits.
- **Example:**

```js
console.log(m.f64.jacobiArccn(0.5, 0.5));
```

```text
1.1424290580457772
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobiArcdn`

**In plain words:** Gives the argument `u` for which the Jacobi function dn has the value `x`. You need it to undo a call of jacobiDn.

- **Call:** `m.f64.jacobiArcdn(x, m)`. Single precision: `m.f32.jacobiArcdn(x, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | none | The value of dn. | greater than 0, at most 1 |
| `m` | `number` | none | The parameter m. | greater than 0, at most 1 |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `x` or `m`: the value is not finite or is outside the limit in the table. Give `x` and `m` inside the limits.
- **Example:**

```js
console.log(m.f64.jacobiArcdn(0.8, 0.5));
```

```text
1.099675477493004
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobiEpsilon`

**In plain words:** Gives the Jacobi epsilon function. It is the integral of dn squared, and you need it for arc lengths on an ellipse.

- **Call:** `m.f64.jacobiEpsilon(u, m)`. Single precision: `m.f32.jacobiEpsilon(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite, or `m` is not from 0 to 1. Correct the named argument.
- **Example:**

```js
console.log(m.f64.jacobiEpsilon(0.5, 0.5));
```

```text
0.4806251458083826
```

- **Method:** It writes epsilon with the incomplete elliptic integral of the second kind and the amplitude.

### `jacobiZeta`

**In plain words:** Gives the Jacobi zeta function. It is the part of epsilon that repeats, and you need it in series for the theta functions.

- **Call:** `m.f64.jacobiZeta(u, m)`. Single precision: `m.f32.jacobiZeta(u, m)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | `number` | none | The argument. | any finite number |
| `m` | `number` | none | The parameter m. | 0 to 1, both included |

- **Result:** `number`. A real number.
- **Errors:**
  - `invalid_input` with `input` `u` or `m`: the value is not finite, or `m` is not from 0 to 1. Correct the named argument.
- **Example:**

```js
console.log(m.f64.jacobiZeta(0.5, 0.5));
```

```text
0.11638850054726674
```

- **Method:** It uses the incomplete integral of the second kind, the complete integrals and the amplitude.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

- **Call:** `m.f64.theta1(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta1(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.theta1(0.3, 0.1, 0.2, 0));
```

```text
{ re: 0.3535193315286892, im: 0.1178636035434599 }
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

- **Call:** `m.f64.theta2(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta2(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.theta2(0.3, 0.1, 0.2, 0));
```

```text
{ re: 1.318908313359386, im: -0.05239730825753656 }
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

- **Call:** `m.f64.theta3(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta3(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.theta3(0.3, 0.1, 0.2, 0));
```

```text
{ re: 1.3380122452445202, im: -0.04669885738620094 }
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

- **Call:** `m.f64.theta4(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta4(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release).
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.theta4(0.3, 0.1, 0.2, 0));
```

```text
{ re: 0.6644948584549781, im: 0.044248699147754283 }
```

- **Method:** It adds the terms of its series until the next term is too small to matter.

### `theta1Prime`

**In plain words:** Tells you the derivative of theta function number 1 with respect to `z`. You need it when a formula uses the rate of change of theta 1.

- **Call:** `m.f64.theta1Prime(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta1Prime(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `q`: a part is not finite, or the size of `q` is more than 0.6. A very large imaginary part of `z` gives `no_value`. Use a smaller `z` and `q`.
- **Example:**

```js
console.log(m.f64.theta1Prime(0.3, 0.1, 0.2, 0));
```

```text
{ re: 1.1798820003406774, im: -0.0015286598622396026 }
```

- **Method:** It adds the terms of the derivative series until the next term is too small to matter.

### `theta2Prime`

**In plain words:** Tells you the derivative of theta function number 2 with respect to `z`. You need it when a formula uses the rate of change of theta 2.

- **Call:** `m.f64.theta2Prime(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta2Prime(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `q`: a part is not finite, or the size of `q` is more than 0.6. A very large imaginary part of `z` gives `no_value`. Use a smaller `z` and `q`.
- **Example:**

```js
console.log(m.f64.theta2Prime(0.3, 0.1, 0.2, 0));
```

```text
{ re: -0.5291341075828399, im: -0.15838429034743925 }
```

- **Method:** It adds the terms of the derivative series until the next term is too small to matter.

### `theta3Prime`

**In plain words:** Tells you the derivative of theta function number 3 with respect to `z`. You need it when a formula uses the rate of change of theta 3.

- **Call:** `m.f64.theta3Prime(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta3Prime(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `q`: a part is not finite, or the size of `q` is more than 0.6. A very large imaginary part of `z` gives `no_value`. Use a smaller `z` and `q`.
- **Example:**

```js
console.log(m.f64.theta3Prime(0.3, 0.1, 0.2, 0));
```

```text
{ re: -0.4736828076769382, im: -0.13484007289370087 }
```

- **Method:** It adds the terms of the derivative series until the next term is too small to matter.

### `theta4Prime`

**In plain words:** Tells you the derivative of theta function number 4 with respect to `z`. You need it when a formula uses the rate of change of theta 4.

- **Call:** `m.f64.theta4Prime(zRe, zIm, qRe, qIm)`. Single precision: `m.f32.theta4Prime(zRe, zIm, qRe, qIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `qRe` | `number` | none | Real part of the nome q. | finite, with qIm: abs(q) at most 0.6 |
| `qIm` | `number` | none | Imaginary part of the nome q. | finite |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `q`: a part is not finite, or the size of `q` is more than 0.6. A very large imaginary part of `z` gives `no_value`. Use a smaller `z` and `q`.
- **Example:**

```js
console.log(m.f64.theta4Prime(0.3, 0.1, 0.2, 0));
```

```text
{ re: 0.4478882038314779, im: 0.13102978719618608 }
```

- **Method:** It adds the terms of the derivative series until the next term is too small to matter.

### `thetaTau`

**In plain words:** Gives the four theta values at `z` for a given `tau`, in one call. You need it when you use all four theta functions and know `tau` rather than the nome.

- **Call:** `m.f64.thetaTau(zRe, zIm, tauRe, tauIm)`. Single precision: `m.f32.thetaTau(zRe, zIm, tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `ThetaValues`. A frozen array of four `Complex` values: theta 1, theta 2, theta 3 and theta 4. An array of four `Complex` values: theta 1, theta 2, theta 3 and theta 4.
- **Errors:**
  - `invalid_input` with `input` `z` or `tau`: a part is not finite, or the imaginary part of `tau` is 0 or less. A very large imaginary part of `z` gives `no_value`. Correct the named argument.
- **Example:**

```js
console.log(m.f64.thetaTau(0.3, 0.1, 0.1, 1.2));
```

```text
[
  { re: 0.22468633707017924, im: 0.0922258478619397 },
  { re: 0.7480129053449274, im: 0.03580811572741218 },
  { re: 1.0385385384338472, im: 0.007010520085702044 },
  { re: 0.9614620097570888, im: -0.007010232789678239 }
]
```

- **Method:** It finds the nome from `tau` and then adds the four theta series.

### `dedekindEta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `m.f64.dedekindEta(tauRe, tauIm)`. Single precision: `m.f32.dedekindEta(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.dedekindEta(0.1, 1.2));
```

```text
{ re: 0.729844359380083, im: 0.0188831925200341 }
```

- **Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `eisensteinE4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

- **Call:** `m.f64.eisensteinE4(tauRe, tauIm)`. Single precision: `m.f32.eisensteinE4(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.eisensteinE4(0.1, 1.2));
```

```text
{ re: 1.10338489740014, im: 0.07555802320459575 }
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `eisensteinE6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

- **Call:** `m.f64.eisensteinE6(tauRe, tauIm)`. Single precision: `m.f32.eisensteinE6(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.eisensteinE6(0.1, 1.2));
```

```text
{ re: 0.7818409108137172, im: -0.16193710417802204 }
```

- **Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `modularDiscriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

- **Call:** `m.f64.modularDiscriminant(tauRe, tauIm)`. Single precision: `m.f32.modularDiscriminant(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.modularDiscriminant(0.1, 1.2));
```

```text
{ re: 0.00042787946743127895, im: 0.00030599129407490357 }
```

- **Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `kleinJ`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

- **Call:** `m.f64.kleinJ(tauRe, tauIm)`. Single precision: `m.f32.kleinJ(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen. A complex number. It is 1728 at `tau` = i.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.kleinJ(0.1, 1.2));
```

```text
{ re: 2352.6542611827203, im: -1038.5094532497762 }
```

- **Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `eisensteinE2`

**In plain words:** Tells you the Eisenstein series E2 at `tau`. You need it for the rate of change of the discriminant and in formulas that use quasi-modular forms.

- **Call:** `m.f64.eisensteinE2(tauRe, tauIm)`. Single precision: `m.f32.eisensteinE2(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `tau`: a part is not finite, or the imaginary part is 0 or less. `unsupported` with `input` `tau`: the point is so far from the origin that the whole-number steps do not fit. Give a `tau` that is nearer to the origin.
- **Example:**

```js
console.log(m.f64.eisensteinE2(0.1, 1.2));
```

```text
{ re: 0.9896740535231445, im: -0.00751703324292348 }
```

- **Method:** It uses the q-series of E2 after a move of `tau` to the fundamental domain.

### `weierstrassG2`

**In plain words:** Tells you the Weierstrass invariant g2 of the lattice with periods 1 and `tau`. You need it to set up the Weierstrass functions.

- **Call:** `m.f64.weierstrassG2(tauRe, tauIm)`. Single precision: `m.f32.weierstrassG2(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `tau`: a part is not finite, or the imaginary part is 0 or less. `unsupported` with `input` `tau`: the point is too far from the origin. Give a `tau` that is nearer to the origin.
- **Example:**

```js
console.log(m.f64.weierstrassG2(0.1, 1.2));
```

```text
{ re: 143.3062932218582, im: 9.813384480914312 }
```

- **Method:** It uses the Eisenstein series: g2 is a multiple of E4 and g3 is a multiple of E6.

### `weierstrassG3`

**In plain words:** Tells you the Weierstrass invariant g3 of the lattice with periods 1 and `tau`. You need it to set up the Weierstrass functions.

- **Call:** `m.f64.weierstrassG3(tauRe, tauIm)`. Single precision: `m.f32.weierstrassG3(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `tau`: a part is not finite, or the imaginary part is 0 or less. `unsupported` with `input` `tau`: the point is too far from the origin. Give a `tau` that is nearer to the origin.
- **Example:**

```js
console.log(m.f64.weierstrassG3(0.1, 1.2));
```

```text
{ re: 222.7121193337425, im: -46.12876503574182 }
```

- **Method:** It uses the Eisenstein series: g2 is a multiple of E4 and g3 is a multiple of E6.

### `weierstrassP`

**In plain words:** Gives the Weierstrass elliptic function P at `z` for the lattice with periods 1 and `tau`. You need it for problems with a doubly periodic function.

- **Call:** `m.f64.weierstrassP(zRe, zIm, tauRe, tauIm)`. Single precision: `m.f32.weierstrassP(zRe, zIm, tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `tau`: a part is not finite, or the imaginary part of `tau` is 0 or less. `unsupported`: `tau` is too far from the origin. `no_value`: `z` is too large for the lattice. Correct the named argument.
- **Example:**

```js
console.log(m.f64.weierstrassP(0.3, 0.1, 0.1, 1.2));
```

```text
{ re: 8.572217736979862, im: -5.442989227767724 }
```

- **Method:** It writes P with theta functions.

### `weierstrassPPrime`

**In plain words:** Gives the derivative of the Weierstrass function P at `z` for the lattice with periods 1 and `tau`. You need it for problems with a doubly periodic function.

- **Call:** `m.f64.weierstrassPPrime(zRe, zIm, tauRe, tauIm)`. Single precision: `m.f32.weierstrassPPrime(zRe, zIm, tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `tau`: a part is not finite, or the imaginary part of `tau` is 0 or less. `unsupported`: `tau` is too far from the origin. `no_value`: `z` is too large for the lattice. Correct the named argument.
- **Example:**

```js
console.log(m.f64.weierstrassPPrime(0.3, 0.1, 0.1, 1.2));
```

```text
{ re: -31.14075944369938, im: 54.79251299457626 }
```

- **Method:** It writes the derivative with theta functions.

### `weierstrassZeta`

**In plain words:** Gives the Weierstrass zeta function at `z` for the lattice with periods 1 and `tau`. You need it for problems with a doubly periodic function.

- **Call:** `m.f64.weierstrassZeta(zRe, zIm, tauRe, tauIm)`. Single precision: `m.f32.weierstrassZeta(zRe, zIm, tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `tau`: a part is not finite, or the imaginary part of `tau` is 0 or less. `unsupported`: `tau` is too far from the origin. `no_value`: `z` is too large for the lattice. Correct the named argument.
- **Example:**

```js
console.log(m.f64.weierstrassZeta(0.3, 0.1, 0.1, 1.2));
```

```text
{ re: 2.961035419152017, im: -1.0706579819114757 }
```

- **Method:** It uses the log-derivative of the Weierstrass sigma function.

### `weierstrassSigma`

**In plain words:** Gives the Weierstrass sigma function at `z` for the lattice with periods 1 and `tau`. You need it for problems with a doubly periodic function.

- **Call:** `m.f64.weierstrassSigma(zRe, zIm, tauRe, tauIm)`. Single precision: `m.f32.weierstrassSigma(zRe, zIm, tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | `number` | none | Real part of z. | finite |
| `zIm` | `number` | none | Imaginary part of z. | finite |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Complex`. An object with two fields: `re` (the real part, `number`) and `im` (the imaginary part, `number`). The object is frozen.
- **Errors:**
  - `invalid_input` with `input` `z` or `tau`: a part is not finite, or the imaginary part of `tau` is 0 or less. `unsupported`: `tau` is too far from the origin. `no_value`: `z` is too large for the lattice. Correct the named argument.
- **Example:**

```js
console.log(m.f64.weierstrassSigma(0.3, 0.1, 0.1, 1.2));
```

```text
{ re: 0.3002442567084041, im: 0.09804155526645537 }
```

- **Method:** It writes sigma with theta functions.

### `reduceTau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

- **Call:** `m.f64.reduceTau(tauRe, tauIm)`. Single precision: `m.f32.reduceTau(tauRe, tauIm)` takes the same inputs, rounds each to single precision, computes in single precision and widens the result to `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | `number` | none | Real part of tau. | finite |
| `tauIm` | `number` | none | Imaginary part of tau. | finite, greater than 0 |

- **Result:** `Reduced`. An object with six fields: `tau` (a `Complex`, the new point), `a`, `b`, `c` and `d` (`number`, the whole numbers of the matrix) and `eta_root` (`number`, a whole number from 0 to 23). A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.
- **Errors:**
  - Each error is an `EllipticModularError`. Its `code` is `invalid_input` for a bad input (the member `input` names the argument), `no_value` or `unsupported` when the point is outside what the module can compute, and `no_convergence` when an iteration does not settle.
  - Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type.
  - What to correct: give inputs inside the limits of the table.
- **Example:**

```js
console.log(m.f64.reduceTau(0.7, 0.3));
```

```text
{
  tau: { re: -0.33333333333333326, im: 1.6666666666666663 },
  a: -2,
  b: 1,
  c: 1,
  d: -1,
  eta_root: 18
}
```

- **Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `automorphyFactor`

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

- **Call:** `m.f64.automorphyFactor()`. It is the same call in `m.f32`.
- **Inputs:** none. The name is reserved in this package.
- **Result:** None. The call never returns (`never` in TypeScript).
- **Errors:** It always throws an `EllipticModularError` with `status` 100 and `code` `bad_call`. Compute `c * tau + d` yourself from the fields of `reduceTau`.
- **Example:**

```js
try {
  m.f64.automorphyFactor();
} catch (error) {
  console.log(error.status, error.code);
}
```

```text
100 bad_call
```

- **Method:** The package reserves the name and computes nothing.

## Errors

A failed call throws `EllipticModularError`.
It has the members `status`, `code`, `input` and `reason`.

- `status` is the full C code, with the argument position.
- `code` is the status name.
- `input` names the argument.
- `reason` is the detail text.

| Code | Number | Meaning |
| --- | --- | --- |
| `ok` | 0 | No error. |
| `invalid_input` | 1 | An input is outside its limits. Correct the argument that `input` names. |
| `unsupported` | 2 | The input is valid, but this release does not compute it. |
| `no_value` | 3 | The function has no finite value at this input. |
| `no_convergence` | 4 | An iteration did not settle. |
| `null_pointer` | 5 | A pointer was null. The wrapper does not give this. |
| `panic` | 6 | The module panicked. |
| `unknown_error` | 7 | An error with no known name. |
| `bad_call` | 100 | An unknown name, a wrong argument count or a reserved function. |

A panic in the module is a `WebAssembly.RuntimeError`, not an `EllipticModularError`.

## Number types

- All arguments and results are JavaScript numbers.
- A complex input uses two arguments: the real part, then the imaginary part.
- A complex result is a frozen object `{re, im}`.
- Angles `phi` are in radians.
- `f64` computes in double precision.
- `f32` rounds each input to single precision, computes in single precision and widens the result.
- Use one module instance for each thread.
- The type names `Complex`, `SnCnDn`, `SnCnDnComplex`, `Reduced` and `ThetaValues` are in `elliptic-modular.d.ts`.

## Accuracy

The repository holds a validation report.
It compares each function with reference values of high precision, in `f64` and in `f32`.
It gives the largest error as a number of units of `eps * scale`, where `eps` is the rounding step of the number type.
In `f64`, the largest error is 18140 (function `jacobi_cn`), and the middle value over all functions is 1.461. In `f32`, the largest error is 44.1 (function `jacobi_cn`), and the middle value is 1.551. A large value comes from a point where the exact answer is near 0, so the scale is small.
The package gives no other accuracy guarantee.

## Release notes

- Unreleased: no change in the JavaScript and TypeScript package. This page now has a section for each function.
- 0.1.1 (2026-12-12 on npm): the package `@ricemath/elliptic-modular` runs the WebAssembly module in `f64` and `f32`.
- 0.1.0 (2026-12-07): the Rust library, which the module wraps, was released first. The npm package did not exist yet.

The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

- Every number comes from the packaged `elliptic-modular.wasm` file.
  The JavaScript wrapper computes nothing itself.
- The module import list is empty: no WASI, no JavaScript math import.
- A call replaces the argument list, the result list and the error record of its instance.
  Do not share an instance between threads.
- The argument list limit is 16,777,216 scalar values. A larger list gives `bad_call`.
- Read the full maintainer text in [docs/wasm.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
