# @ricemath/elliptic-modular, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
It works in double precision (`f64`) and in single precision (`f32`).
Every number comes from the packaged `elliptic-modular.wasm` file (a WebAssembly module).
The JavaScript wrapper computes nothing itself. TypeScript types are in the package.

## Install

```sh
npm install @ricemath/elliptic-modular@0.1.2
```

- Version 0.1.1 is on npm (released 2026-12-12).
- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. It has no dependency.
- Import line: `import {load, EllipticModularError} from "@ricemath/elliptic-modular";`

## Quick start

### Node

This program gets results and shows one error.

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

### Browser

Call `load()` with no argument.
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
Both have the same functions. Each function name is a member of `Functions` in `elliptic-modular.d.ts`.
Each example below runs after `const m = await load();`.
`m.f64.call(name, args)` calls a module function by its name and returns an array of numbers.

Not in this language: automorphyFactor. It is reserved and always throws status 100.

Index: [`ellipk`](#ellipk), [`ellipe`](#ellipe), [`ellipf`](#ellipf), [`ellipeIncomplete`](#ellipeincomplete), [`ellippi`](#ellippi), [`ellippiIncomplete`](#ellippiincomplete), [`carlsonRf`](#carlsonrf), [`carlsonRd`](#carlsonrd), [`carlsonRc`](#carlsonrc), [`carlsonRj`](#carlsonrj), [`carlsonRg`](#carlsonrg), [`nome`](#nome), [`parameterFromNome`](#parameterfromnome), [`jacobiSnCnDn`](#jacobisncndn), [`jacobiSn`](#jacobisn), [`jacobiCn`](#jacobicn), [`jacobiDn`](#jacobidn), [`jacobiAm`](#jacobiam), [`jacobiSnCnDnAnyM`](#jacobisncndnanym), [`jacobiSnAnyM`](#jacobisnanym), [`jacobiCnAnyM`](#jacobicnanym), [`jacobiDnAnyM`](#jacobidnanym), [`jacobiSnCnDnComplex`](#jacobisncndncomplex), [`jacobiSnComplex`](#jacobisncomplex), [`jacobiCnComplex`](#jacobicncomplex), [`jacobiDnComplex`](#jacobidncomplex), [`jacobiArcsn`](#jacobiarcsn), [`jacobiArccn`](#jacobiarccn), [`jacobiArcdn`](#jacobiarcdn), [`jacobiEpsilon`](#jacobiepsilon), [`jacobiZeta`](#jacobizeta), [`theta1`](#theta1), [`theta2`](#theta2), [`theta3`](#theta3), [`theta4`](#theta4), [`theta1Prime`](#theta1prime), [`theta2Prime`](#theta2prime), [`theta3Prime`](#theta3prime), [`theta4Prime`](#theta4prime), [`thetaTau`](#thetatau), [`dedekindEta`](#dedekindeta), [`eisensteinE2`](#eisensteine2), [`eisensteinE4`](#eisensteine4), [`eisensteinE6`](#eisensteine6), [`modularDiscriminant`](#modulardiscriminant), [`kleinJ`](#kleinj), [`weierstrassG2`](#weierstrassg2), [`weierstrassG3`](#weierstrassg3), [`weierstrassP`](#weierstrassp), [`weierstrassPPrime`](#weierstrasspprime), [`weierstrassZeta`](#weierstrasszeta), [`weierstrassSigma`](#weierstrasssigma), [`reduceTau`](#reducetau)

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:** `m.f64.ellipk(m)` returns a number. `m.f32.ellipk` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none | The parameter. | a real number. It must be a finite number and not more than 1. |

**Result:** A number. A real number greater than 0. It is pi/2 when `m` is 0.

**Errors:** Throws `EllipticModularError`. Cause: `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.ellipk(0.5));
// > 1.8540746773013717
```

**Method:** It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:** `m.f64.ellipe(m)` returns a number. `m.f32.ellipe` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none | The parameter. | a real number. It must be a finite number and not more than 1. |

**Result:** A number. A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:** Throws `EllipticModularError`. Cause: `m` is not finite or is more than 1. It can fail when the iteration does not settle. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.ellipe(0.5));
// > 1.3506438810476753
```

**Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `ellipf`

**In plain words:** Carlson symmetric integrals and real incomplete elliptic integrals.

**Call:** `m.f64.ellipf(phi, m)` returns a number. `m.f32.ellipf` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | number | radians | The amplitude angle. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Carlson finite nonnegative arguments with at most one zero; RD z>0; RC x>=0,y!=0. Finite phi, finite m<=1; F at m=1 crossing pi/2: NoValue. Duplication cap 1000; spread tolerance EPSILON^(1/4)/4; fifth-order integral expansion. Overflow: NoValue; underflow rounds to zero.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.ellipf(0.5, 0.5));
// > 0.5104671356280048
```

**Method:** It uses these definitions: RF = integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-1/2) dt/2; RD = 3 integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-3/2) dt/2; RC=RF(x,y,y), principal value for y<0; F=s RF(c^2,1-m s^2,1)+2jK; E=s RF-m s^3 RD/3+2jE.

### `ellipeIncomplete`

**In plain words:** Carlson symmetric integrals and real incomplete elliptic integrals.

**Call:** `m.f64.ellipeIncomplete(phi, m)` returns a number. `m.f32.ellipeIncomplete` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `phi` | number | radians | The amplitude angle. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Carlson finite nonnegative arguments with at most one zero; RD z>0; RC x>=0,y!=0. Finite phi, finite m<=1; F at m=1 crossing pi/2: NoValue. Duplication cap 1000; spread tolerance EPSILON^(1/4)/4; fifth-order integral expansion. Overflow: NoValue; underflow rounds to zero.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.ellipeIncomplete(0.5, 0.5));
// > 0.48991095979251725
```

**Method:** It uses these definitions: RF = integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-1/2) dt/2; RD = 3 integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-3/2) dt/2; RC=RF(x,y,y), principal value for y<0; F=s RF(c^2,1-m s^2,1)+2jK; E=s RF-m s^3 RD/3+2jE.

### `ellippi`

**In plain words:** Carlson RJ/RG and real third-kind elliptic integrals.

**Call:** `m.f64.ellippi(n, m)` returns a number. `m.f32.ellippi` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | The characteristic. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: RJ finite x,y,z>=0, at most one zero, p>0; RG finite x,y,z>=0, two zeros gives sqrt(z)/2. Pi finite n<1,m<1; incomplete finite n<1,phi,m<=1, m=1 crossing pi/2 gives NoValue. Duplication cap 1000; degree-five integral expansion, tolerance EPSILON^(1/4)/4; overflow NoValue.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.ellippi(0.3, 0.5));
// > 2.2503768219439464
```

**Method:** It uses these definitions: RJ=3/2 integral dt/((t+p)sqrt((t+x)(t+y)(t+z))); 2RG=zRF-(x-z)(y-z)RD/3+sqrt(xy/z); Pi=RF(0,1-m,1)+n RJ(0,1-m,1,1-n)/3; incomplete Pi=s RF(c^2,y,1)+n s^3 RJ(c^2,y,1,1-n s^2)/3+2j Pi(n|m).

### `ellippiIncomplete`

**In plain words:** Carlson RJ/RG and real third-kind elliptic integrals.

**Call:** `m.f64.ellippiIncomplete(n, phi, m)` returns a number. `m.f32.ellippiIncomplete` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | The characteristic. | A finite number. |
| `phi` | number | radians | The amplitude angle. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: RJ finite x,y,z>=0, at most one zero, p>0; RG finite x,y,z>=0, two zeros gives sqrt(z)/2. Pi finite n<1,m<1; incomplete finite n<1,phi,m<=1, m=1 crossing pi/2 gives NoValue. Duplication cap 1000; degree-five integral expansion, tolerance EPSILON^(1/4)/4; overflow NoValue.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.ellippiIncomplete(0.3, 0.5, 0.5));
// > 0.5233498150899466
```

**Method:** It uses these definitions: RJ=3/2 integral dt/((t+p)sqrt((t+x)(t+y)(t+z))); 2RG=zRF-(x-z)(y-z)RD/3+sqrt(xy/z); Pi=RF(0,1-m,1)+n RJ(0,1-m,1,1-n)/3; incomplete Pi=s RF(c^2,y,1)+n s^3 RJ(c^2,y,1,1-n s^2)/3+2j Pi(n|m).

### `carlsonRf`

**In plain words:** Carlson symmetric integrals and real incomplete elliptic integrals.

**Call:** `m.f64.carlsonRf(x, y, z)` returns a number. `m.f32.carlsonRf` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The first argument. | A finite number. |
| `y` | number | none | The second argument. | A finite number. |
| `z` | number | none | The third argument. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Carlson finite nonnegative arguments with at most one zero; RD z>0; RC x>=0,y!=0. Finite phi, finite m<=1; F at m=1 crossing pi/2: NoValue. Duplication cap 1000; spread tolerance EPSILON^(1/4)/4; fifth-order integral expansion. Overflow: NoValue; underflow rounds to zero.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.carlsonRf(1, 2, 3));
// > 0.7269459354689083
```

**Method:** It uses these definitions: RF = integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-1/2) dt/2; RD = 3 integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-3/2) dt/2; RC=RF(x,y,y), principal value for y<0; F=s RF(c^2,1-m s^2,1)+2jK; E=s RF-m s^3 RD/3+2jE.

### `carlsonRd`

**In plain words:** Carlson symmetric integrals and real incomplete elliptic integrals.

**Call:** `m.f64.carlsonRd(x, y, z)` returns a number. `m.f32.carlsonRd` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The first argument. | A finite number. |
| `y` | number | none | The second argument. | A finite number. |
| `z` | number | none | The third argument. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Carlson finite nonnegative arguments with at most one zero; RD z>0; RC x>=0,y!=0. Finite phi, finite m<=1; F at m=1 crossing pi/2: NoValue. Duplication cap 1000; spread tolerance EPSILON^(1/4)/4; fifth-order integral expansion. Overflow: NoValue; underflow rounds to zero.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.carlsonRd(1, 2, 3));
// > 0.29046028102899063
```

**Method:** It uses these definitions: RF = integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-1/2) dt/2; RD = 3 integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-3/2) dt/2; RC=RF(x,y,y), principal value for y<0; F=s RF(c^2,1-m s^2,1)+2jK; E=s RF-m s^3 RD/3+2jE.

### `carlsonRc`

**In plain words:** Carlson symmetric integrals and real incomplete elliptic integrals.

**Call:** `m.f64.carlsonRc(x, y)` returns a number. `m.f32.carlsonRc` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The first argument. | A finite number. |
| `y` | number | none | The second argument. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Carlson finite nonnegative arguments with at most one zero; RD z>0; RC x>=0,y!=0. Finite phi, finite m<=1; F at m=1 crossing pi/2: NoValue. Duplication cap 1000; spread tolerance EPSILON^(1/4)/4; fifth-order integral expansion. Overflow: NoValue; underflow rounds to zero.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.carlsonRc(1, 2));
// > 0.7853981633974483
```

**Method:** It uses these definitions: RF = integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-1/2) dt/2; RD = 3 integral (t+x)^(-1/2)(t+y)^(-1/2)(t+z)^(-3/2) dt/2; RC=RF(x,y,y), principal value for y<0; F=s RF(c^2,1-m s^2,1)+2jK; E=s RF-m s^3 RD/3+2jE.

### `carlsonRj`

**In plain words:** Carlson RJ/RG and real third-kind elliptic integrals.

**Call:** `m.f64.carlsonRj(x, y, z, p)` returns a number. `m.f32.carlsonRj` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The first argument. | A finite number. |
| `y` | number | none | The second argument. | A finite number. |
| `z` | number | none | The third argument. | A finite number. |
| `p` | number | none | The fourth argument. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: RJ finite x,y,z>=0, at most one zero, p>0; RG finite x,y,z>=0, two zeros gives sqrt(z)/2. Pi finite n<1,m<1; incomplete finite n<1,phi,m<=1, m=1 crossing pi/2 gives NoValue. Duplication cap 1000; degree-five integral expansion, tolerance EPSILON^(1/4)/4; overflow NoValue.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.carlsonRj(1, 2, 3, 4));
// > 0.2398480997495677
```

**Method:** It uses these definitions: RJ=3/2 integral dt/((t+p)sqrt((t+x)(t+y)(t+z))); 2RG=zRF-(x-z)(y-z)RD/3+sqrt(xy/z); Pi=RF(0,1-m,1)+n RJ(0,1-m,1,1-n)/3; incomplete Pi=s RF(c^2,y,1)+n s^3 RJ(c^2,y,1,1-n s^2)/3+2j Pi(n|m).

### `carlsonRg`

**In plain words:** Carlson RJ/RG and real third-kind elliptic integrals.

**Call:** `m.f64.carlsonRg(x, y, z)` returns a number. `m.f32.carlsonRg` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The first argument. | A finite number. |
| `y` | number | none | The second argument. | A finite number. |
| `z` | number | none | The third argument. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: RJ finite x,y,z>=0, at most one zero, p>0; RG finite x,y,z>=0, two zeros gives sqrt(z)/2. Pi finite n<1,m<1; incomplete finite n<1,phi,m<=1, m=1 crossing pi/2 gives NoValue. Duplication cap 1000; degree-five integral expansion, tolerance EPSILON^(1/4)/4; overflow NoValue.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.carlsonRg(1, 2, 3));
// > 1.4018470999908952
```

**Method:** It uses these definitions: RJ=3/2 integral dt/((t+p)sqrt((t+x)(t+y)(t+z))); 2RG=zRF-(x-z)(y-z)RD/3+sqrt(xy/z); Pi=RF(0,1-m,1)+n RJ(0,1-m,1,1-n)/3; incomplete Pi=s RF(c^2,y,1)+n s^3 RJ(c^2,y,1,1-n s^2)/3+2j Pi(n|m).

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:** `m.f64.nome(m)` returns a number. `m.f32.nome` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A number. A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:** Throws `EllipticModularError`. Cause: `m` is not a number from 0 to 1. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.nome(0.5));
// > 0.04321391826377225
```

**Method:** It uses a fast series for `m` up to one half, and the complementary parameter above that.

### `parameterFromNome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:** `m.f64.parameterFromNome(q)` returns a number. `m.f32.parameterFromNome` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none | The nome. | a real number from 0 to 1, including both. |

**Result:** A number. A real number `m` from 0 to 1.

**Errors:** Throws `EllipticModularError`. Cause: `q` is not a number from 0 to 1. It can fail when the iteration does not settle. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.parameterFromNome(0.04321391826377225));
// > 0.49999999999999967
```

**Method:** It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).

### `jacobiSnCnDn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:** `m.f64.jacobiSnCnDn(u, m)` returns a `SnCnDn`. `m.f32.jacobiSnCnDn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | any finite real number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A frozen object `{sn, cn, dn}`: three numbers. Three real numbers: sn, cn and dn.

**Errors:** Throws `EllipticModularError`. Cause: `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiSnCnDn(0.3, 0.5)));
// > {"sn":0.2934127331684554,"cn":0.9559858618277871,"dn":0.9782405041743613}
```

**Method:** It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.

### `jacobiSn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:** `m.f64.jacobiSn(u, m)` returns a number. `m.f32.jacobiSn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | any finite real number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A number. A real number from -1 to 1.

**Errors:** Throws `EllipticModularError`. Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.jacobiSn(0.3, 0.5));
// > 0.2934127331684554
```

**Method:** It uses the descending Landen transformation.

### `jacobiCn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:** `m.f64.jacobiCn(u, m)` returns a number. `m.f32.jacobiCn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | any finite real number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A number. A real number from -1 to 1.

**Errors:** Throws `EllipticModularError`. Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.jacobiCn(0.3, 0.5));
// > 0.9559858618277871
```

**Method:** It uses the descending Landen transformation.

### `jacobiDn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:** `m.f64.jacobiDn(u, m)` returns a number. `m.f32.jacobiDn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | any finite real number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A number. A real number. It is never less than the square root of 1 - `m`.

**Errors:** Throws `EllipticModularError`. Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.jacobiDn(0.3, 0.5));
// > 0.9782405041743613
```

**Method:** It uses the descending Landen transformation.

### `jacobiAm`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:** `m.f64.jacobiAm(u, m)` returns a number. `m.f32.jacobiAm` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | any finite real number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A number. A real number, in radians.

**Errors:** Throws `EllipticModularError`. Cause: `u` is not finite. `m` is not a number from 0 to 1. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(m.f64.jacobiAm(0.3, 0.5));
// > 0.2977947491298303
```

**Method:** It uses the descending Landen transformation and builds the angle from its steps.

### `jacobiSnCnDnAnyM`

**In plain words:** The Jacobi elliptic functions sn, cn, dn of a real argument u and every finite parameter m.

**Call:** `m.f64.jacobiSnCnDnAnyM(u, m)` returns a `SnCnDn`. `m.f32.jacobiSnCnDnAnyM` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A frozen object `{sn, cn, dn}`: three numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite (else InvalidInput m), u finite and the scaled argument finite (else InvalidInput u); not accurate when -m / (1 - m) rounds to 1. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiSnCnDnAnyM(0.3, 1.5)));
// > {"sn":0.28921985591153093,"cn":0.9572626990259848,"dn":0.9351619177552997}
```

**Method:** It uses these definitions: m in [0, 1]: jacobi_sn_cn_dn; m > 1: reciprocal modulus transformation; m < 0: imaginary modulus transformation.

### `jacobiSnAnyM`

**In plain words:** The Jacobi elliptic functions sn, cn, dn of a real argument u and every finite parameter m.

**Call:** `m.f64.jacobiSnAnyM(u, m)` returns a number. `m.f32.jacobiSnAnyM` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite (else InvalidInput m), u finite and the scaled argument finite (else InvalidInput u); not accurate when -m / (1 - m) rounds to 1. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiSnAnyM(0.3, 1.5));
// > 0.28921985591153093
```

**Method:** It uses these definitions: m in [0, 1]: jacobi_sn_cn_dn; m > 1: reciprocal modulus transformation; m < 0: imaginary modulus transformation.

### `jacobiCnAnyM`

**In plain words:** The Jacobi elliptic functions sn, cn, dn of a real argument u and every finite parameter m.

**Call:** `m.f64.jacobiCnAnyM(u, m)` returns a number. `m.f32.jacobiCnAnyM` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite (else InvalidInput m), u finite and the scaled argument finite (else InvalidInput u); not accurate when -m / (1 - m) rounds to 1. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiCnAnyM(0.3, 1.5));
// > 0.9572626990259848
```

**Method:** It uses these definitions: m in [0, 1]: jacobi_sn_cn_dn; m > 1: reciprocal modulus transformation; m < 0: imaginary modulus transformation.

### `jacobiDnAnyM`

**In plain words:** The Jacobi elliptic functions sn, cn, dn of a real argument u and every finite parameter m.

**Call:** `m.f64.jacobiDnAnyM(u, m)` returns a number. `m.f32.jacobiDnAnyM` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite (else InvalidInput m), u finite and the scaled argument finite (else InvalidInput u); not accurate when -m / (1 - m) rounds to 1. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiDnAnyM(0.3, 1.5));
// > 0.9351619177552997
```

**Method:** It uses these definitions: m in [0, 1]: jacobi_sn_cn_dn; m > 1: reciprocal modulus transformation; m < 0: imaginary modulus transformation.

### `jacobiSnCnDnComplex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:** `m.f64.jacobiSnCnDnComplex(zRe, zIm, m)` returns a `SnCnDnComplex`. `m.f32.jacobiSnCnDnComplex` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A frozen object `{sn, cn, dn}`: each field is a `Complex` object `{re, im}`. Three complex numbers: sn, cn and dn.

**Errors:** Throws `EllipticModularError`. Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiSnCnDnComplex(0.2, 0.1, 0.5)));
// > {"sn":{"re":0.19947443541348164,"im":0.09727823945224338},"cn":{"re":0.984916829945333,"im":-0.019701685769579914},"dn":{"re":0.9924374422160829,"im":-0.009776193978244117}}
```

**Method:** It splits the input in two parts and joins the real Jacobi values with an addition formula.

### `jacobiSnComplex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:** `m.f64.jacobiSnComplex(zRe, zIm, m)` returns a `Complex`. `m.f32.jacobiSnComplex` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiSnComplex(0.2, 0.1, 0.5)));
// > {"re":0.19947443541348164,"im":0.09727823945224338}
```

**Method:** It takes sn from the joined complex values.

### `jacobiCnComplex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:** `m.f64.jacobiCnComplex(zRe, zIm, m)` returns a `Complex`. `m.f32.jacobiCnComplex` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiCnComplex(0.2, 0.1, 0.5)));
// > {"re":0.984916829945333,"im":-0.019701685769579914}
```

**Method:** It takes cn from the joined complex values.

### `jacobiDnComplex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:** `m.f64.jacobiDnComplex(zRe, zIm, m)` returns a `Complex`. `m.f32.jacobiDnComplex` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `m` | number | none | The parameter. | a real number from 0 to 1, including both. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.jacobiDnComplex(0.2, 0.1, 0.5)));
// > {"re":0.9924374422160829,"im":-0.009776193978244117}
```

**Method:** It takes dn from the joined complex values.

### `jacobiArcsn`

**In plain words:** The inverse Jacobi functions arcsn, arccn, arcdn and the Jacobi epsilon and zeta functions of a real argument.

**Call:** `m.f64.jacobiArcsn(x, m)` returns a number. `m.f32.jacobiArcsn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The value of the function. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite in [0, 1] (else InvalidInput m); x in [-1, 1] (arcdn: m > 0, x in [sqrt(1-m), 1]) else InvalidInput x; a value at m = 1 past a singularity of F is NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiArcsn(0.5, 0.5));
// > 0.5356227328054033
```

**Method:** It uses these definitions: arcsn = F(asin x | m); arccn = F(atan2(sqrt((1-x)(1+x)), x) | m); arcdn = F(asin(sqrt((1-x)(1+x)/m)) | m); epsilon = E(am(u | m) | m); zeta = epsilon - u E(m)/K(m), epsilon at m = 1.

### `jacobiArccn`

**In plain words:** The inverse Jacobi functions arcsn, arccn, arcdn and the Jacobi epsilon and zeta functions of a real argument.

**Call:** `m.f64.jacobiArccn(x, m)` returns a number. `m.f32.jacobiArccn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The value of the function. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite in [0, 1] (else InvalidInput m); x in [-1, 1] (arcdn: m > 0, x in [sqrt(1-m), 1]) else InvalidInput x; a value at m = 1 past a singularity of F is NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiArccn(0.5, 0.5));
// > 1.1424290580457772
```

**Method:** It uses these definitions: arcsn = F(asin x | m); arccn = F(atan2(sqrt((1-x)(1+x)), x) | m); arcdn = F(asin(sqrt((1-x)(1+x)/m)) | m); epsilon = E(am(u | m) | m); zeta = epsilon - u E(m)/K(m), epsilon at m = 1.

### `jacobiArcdn`

**In plain words:** The inverse Jacobi functions arcsn, arccn, arcdn and the Jacobi epsilon and zeta functions of a real argument.

**Call:** `m.f64.jacobiArcdn(x, m)` returns a number. `m.f32.jacobiArcdn` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | none | The value of the function. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite in [0, 1] (else InvalidInput m); x in [-1, 1] (arcdn: m > 0, x in [sqrt(1-m), 1]) else InvalidInput x; a value at m = 1 past a singularity of F is NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiArcdn(0.9, 0.5));
// > 0.6887927923955088
```

**Method:** It uses these definitions: arcsn = F(asin x | m); arccn = F(atan2(sqrt((1-x)(1+x)), x) | m); arcdn = F(asin(sqrt((1-x)(1+x)/m)) | m); epsilon = E(am(u | m) | m); zeta = epsilon - u E(m)/K(m), epsilon at m = 1.

### `jacobiEpsilon`

**In plain words:** The inverse Jacobi functions arcsn, arccn, arcdn and the Jacobi epsilon and zeta functions of a real argument.

**Call:** `m.f64.jacobiEpsilon(u, m)` returns a number. `m.f32.jacobiEpsilon` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite in [0, 1] (else InvalidInput m); x in [-1, 1] (arcdn: m > 0, x in [sqrt(1-m), 1]) else InvalidInput x; a value at m = 1 past a singularity of F is NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiEpsilon(0.3, 0.5));
// > 0.29561845563432537
```

**Method:** It uses these definitions: arcsn = F(asin x | m); arccn = F(atan2(sqrt((1-x)(1+x)), x) | m); arcdn = F(asin(sqrt((1-x)(1+x)/m)) | m); epsilon = E(am(u | m) | m); zeta = epsilon - u E(m)/K(m), epsilon at m = 1.

### `jacobiZeta`

**In plain words:** The inverse Jacobi functions arcsn, arccn, arcdn and the Jacobi epsilon and zeta functions of a real argument.

**Call:** `m.f64.jacobiZeta(u, m)` returns a number. `m.f32.jacobiZeta` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u` | number | none | The argument. | A finite number. |
| `m` | number | none | The parameter. | A finite number. |

**Result:** A number. 

**Errors:** Throws `EllipticModularError`. Limits and causes: m finite in [0, 1] (else InvalidInput m); x in [-1, 1] (arcdn: m > 0, x in [sqrt(1-m), 1]) else InvalidInput x; a value at m = 1 past a singularity of F is NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(m.f64.jacobiZeta(0.3, 0.5));
// > 0.07707646847765584
```

**Method:** It uses these definitions: arcsn = F(asin x | m); arccn = F(atan2(sqrt((1-x)(1+x)), x) | m); arcdn = F(asin(sqrt((1-x)(1+x)/m)) | m); epsilon = E(am(u | m) | m); zeta = epsilon - u E(m)/K(m), epsilon at m = 1.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:** `m.f64.theta1(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta1` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta1(0.2, 0.1, 0.1, 0)));
// > {"re":0.2179207924714363,"im":0.10758382566635395}
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:** `m.f64.theta2(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta2` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta2(0.2, 0.1, 0.1, 0)));
// > {"re":1.1174837322032352,"im":-0.02431558334032849}
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:** `m.f64.theta3(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta3` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta3(0.2, 0.1, 0.1, 0)));
// > {"re":1.1880593789100358,"im":-0.01573971879464602}
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:** `m.f64.theta4(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta4` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta4(0.2, 0.1, 0.1, 0)));
// > {"re":0.8122418972398641,"im":0.015621856521539346}
```

**Method:** It adds the terms of its series until the next term is too small to matter.

### `theta1Prime`

**In plain words:** The four Jacobi theta z derivatives with principal q^(1/4), for complex z and |q| <= 0.6..

**Call:** `m.f64.theta1Prime(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta1Prime` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Check q finite, |q|<1, then z finite, then |q|<=0.6; InvalidInput or Unsupported otherwise. q=0 gives exact zero. NoValue for nonfinite output, NoConvergence after 200 terms.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta1Prime(0.2, 0.1, 0.1, 0)));
// > {"re":1.0786734451525548,"im":-0.016582209508879408}
```

**Method:** It uses these definitions: Differentiate the theta series termwise: theta1 uses 2q^(1/4) sum (-1)^n (2n+1)q^(n(n+1))cos((2n+1)z); theta2 uses -2q^(1/4) sum (2n+1)q^(n(n+1))sin((2n+1)z); theta3 uses -4 sum n q^(n^2)sin(2nz); theta4 adds (-1)^n. Reduce as theta; return sign*f*(S'-2ikS), stopping with an added ln(1+2h) term weight..

### `theta2Prime`

**In plain words:** The four Jacobi theta z derivatives with principal q^(1/4), for complex z and |q| <= 0.6..

**Call:** `m.f64.theta2Prime(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta2Prime` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Check q finite, |q|<1, then z finite, then |q|<=0.6; InvalidInput or Unsupported otherwise. q=0 gives exact zero. NoValue for nonfinite output, NoConvergence after 200 terms.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta2Prime(0.2, 0.1, 0.1, 0)));
// > {"re":-0.24447848222573268,"im":-0.11889181684708619}
```

**Method:** It uses these definitions: Differentiate the theta series termwise: theta1 uses 2q^(1/4) sum (-1)^n (2n+1)q^(n(n+1))cos((2n+1)z); theta2 uses -2q^(1/4) sum (2n+1)q^(n(n+1))sin((2n+1)z); theta3 uses -4 sum n q^(n^2)sin(2nz); theta4 adds (-1)^n. Reduce as theta; return sign*f*(S'-2ikS), stopping with an added ln(1+2h) term weight..

### `theta3Prime`

**In plain words:** The four Jacobi theta z derivatives with principal q^(1/4), for complex z and |q| <= 0.6..

**Call:** `m.f64.theta3Prime(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta3Prime` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Check q finite, |q|<1, then z finite, then |q|<=0.6; InvalidInput or Unsupported otherwise. q=0 gives exact zero. NoValue for nonfinite output, NoConvergence after 200 terms.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta3Prime(0.2, 0.1, 0.1, 0)));
// > {"re":-0.15951350634625194,"im":-0.0744060373409968}
```

**Method:** It uses these definitions: Differentiate the theta series termwise: theta1 uses 2q^(1/4) sum (-1)^n (2n+1)q^(n(n+1))cos((2n+1)z); theta2 uses -2q^(1/4) sum (2n+1)q^(n(n+1))sin((2n+1)z); theta3 uses -4 sum n q^(n^2)sin(2nz); theta4 adds (-1)^n. Reduce as theta; return sign*f*(S'-2ikS), stopping with an added ln(1+2h) term weight..

### `theta4Prime`

**In plain words:** The four Jacobi theta z derivatives with principal q^(1/4), for complex z and |q| <= 0.6..

**Call:** `m.f64.theta4Prime(zRe, zIm, qRe, qIm)` returns a `Complex`. `m.f32.theta4Prime` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `qRe` | number | none | The real part of the nome `q`. | A finite number. |
| `qIm` | number | none | The imaginary part of the nome `q`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Check q finite, |q|<1, then z finite, then |q|<=0.6; InvalidInput or Unsupported otherwise. q=0 gives exact zero. NoValue for nonfinite output, NoConvergence after 200 terms.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.theta4Prime(0.2, 0.1, 0.1, 0)));
// > {"re":0.15827268418522128,"im":0.07394815909897004}
```

**Method:** It uses these definitions: Differentiate the theta series termwise: theta1 uses 2q^(1/4) sum (-1)^n (2n+1)q^(n(n+1))cos((2n+1)z); theta2 uses -2q^(1/4) sum (2n+1)q^(n(n+1))sin((2n+1)z); theta3 uses -4 sum n q^(n^2)sin(2nz); theta4 adds (-1)^n. Reduce as theta; return sign*f*(S'-2ikS), stopping with an added ln(1+2h) term weight..

### `thetaTau`

**In plain words:** Jacobi theta functions of finite z and upper-half-plane tau, with continuous exp(i pi tau/4) phase..

**Call:** `m.f64.thetaTau(zRe, zIm, tauRe, tauIm)` returns a `ThetaValues`. `m.f32.thetaTau` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen array of four `Complex` objects: theta 1, theta 2, theta 3 and theta 4. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Check tau finite with Im tau>0, then z finite. InvalidInput names tau or z. Unsupported tau after 64 transformations; NoValue on overflow; NoConvergence after 200 series terms. Existing q API retains Unsupported q above 0.6.. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.thetaTau(0.2, 0.1, 0.1, 1.2)));
// > [{"re":0.14900165011254912,"im":0.08824076208254628},{"re":0.7667783293609448,"im":0.044943148521116374},{"re":1.0423178302209875,"im":0.009949050419143032},{"re":0.9576827494163119,"im":-0.009948343901243757}]
```

**Method:** It uses these definitions: Shift by round(Re tau), permuting theta3 and theta4 and phasing theta1 and theta2. Below Im tau=0.17 apply S, exchanging theta2 and theta4 with factor (-i tau)^(-1/2) exp(-i z^2/(pi tau)); theta1 has extra +i in this direction. Sum the reduced series with logarithmic factors..

### `dedekindEta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:** `m.f64.dedekindEta(tauRe, tauIm)` returns a `Complex`. `m.f32.dedekindEta` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.dedekindEta(0.1, 1.2)));
// > {"re":0.729844359380083,"im":0.0188831925200341}
```

**Method:** It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.

### `eisensteinE2`

**In plain words:** Quasi-modular Eisenstein series E2 in the upper half plane.

**Call:** `m.f64.eisensteinE2(tauRe, tauIm)` returns a `Complex`. `m.f32.eisensteinE2` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: Finite tau with Im tau > 0; errors from reduce_tau pass through; nonfinite output returns NoValue; at most 64 series terms. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.eisensteinE2(0.1, 1.2)));
// > {"re":0.9896740535231445,"im":-0.00751703324292348}
```

**Method:** It uses these definitions: E2(tp) = 1 - 24 sum n q^n/(1-q^n); E2(tau) = (E2(tp) + 6 i c (c tau+d)/pi)/(c tau+d)^2.

### `eisensteinE4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:** `m.f64.eisensteinE4(tauRe, tauIm)` returns a `Complex`. `m.f32.eisensteinE4` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.eisensteinE4(0.1, 1.2)));
// > {"re":1.10338489740014,"im":0.07555802320459575}
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `eisensteinE6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:** `m.f64.eisensteinE6(tauRe, tauIm)` returns a `Complex`. `m.f32.eisensteinE6` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.eisensteinE6(0.1, 1.2)));
// > {"re":0.7818409108137172,"im":-0.16193710417802204}
```

**Method:** It moves `tau` to the fundamental domain and sums the q-series.

### `modularDiscriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:** `m.f64.modularDiscriminant(tauRe, tauIm)` returns a `Complex`. `m.f32.modularDiscriminant` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.modularDiscriminant(0.1, 1.2)));
// > {"re":0.00042787946743127895,"im":0.00030599129407490357}
```

**Method:** It moves `tau` to the fundamental domain and uses the q-product.

### `kleinJ`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:** `m.f64.kleinJ(tauRe, tauIm)` returns a `Complex`. `m.f32.kleinJ` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. A complex number. It is 1728 at `tau` = i.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.kleinJ(0.1, 1.2)));
// > {"re":2352.6542611827203,"im":-1038.5094532497762}
```

**Method:** It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.

### `weierstrassG2`

**In plain words:** Weierstrass p, its derivative and invariants for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassG2(tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassG2` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; lattice poles and nonfinite results return NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassG2(0.1, 1.2)));
// > {"re":143.3062932218582,"im":9.813384480914312}
```

**Method:** It uses these definitions: g2 = 4 pi^4 E4 / 3; g3 = 8 pi^6 E6 / 27; p and p' from reduced theta quotients, with weights 2 and 3.

### `weierstrassG3`

**In plain words:** Weierstrass p, its derivative and invariants for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassG3(tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassG3` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; lattice poles and nonfinite results return NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassG3(0.1, 1.2)));
// > {"re":222.7121193337425,"im":-46.12876503574182}
```

**Method:** It uses these definitions: g2 = 4 pi^4 E4 / 3; g3 = 8 pi^6 E6 / 27; p and p' from reduced theta quotients, with weights 2 and 3.

### `weierstrassP`

**In plain words:** Weierstrass p, its derivative and invariants for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassP(zRe, zIm, tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassP` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; lattice poles and nonfinite results return NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassP(0.2, 0.1, 0.1, 1.2)));
// > {"re":12.191532706694884,"im":-15.677998433690018}
```

**Method:** It uses these definitions: g2 = 4 pi^4 E4 / 3; g3 = 8 pi^6 E6 / 27; p and p' from reduced theta quotients, with weights 2 and 3.

### `weierstrassPPrime`

**In plain words:** Weierstrass p, its derivative and invariants for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassPPrime(zRe, zIm, tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassPPrime` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; lattice poles and nonfinite results return NoValue. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassPPrime(0.2, 0.1, 0.1, 1.2)));
// > {"re":-29.144182983693135,"im":178.00248687650608}
```

**Method:** It uses these definitions: g2 = 4 pi^4 E4 / 3; g3 = 8 pi^6 E6 / 27; p and p' from reduced theta quotients, with weights 2 and 3.

### `weierstrassZeta`

**In plain words:** Weierstrass zeta and sigma for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassZeta(zRe, zIm, tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassZeta` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; zeta lattice poles and nonfinite results return NoValue; sigma is zero on the lattice; f32 uses f64 intermediates. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassZeta(0.2, 0.1, 0.1, 1.2)));
// > {"re":3.9975598051331893,"im":-2.027358940504621}
```

**Method:** It uses these definitions: w=z/s; e=pi^2 E2(tau')/3; zeta=(e w+pi theta1'(pi w)/theta1(pi w))/s; sigma=s exp(e w^2/2) theta1(pi w)/(pi theta1'(0)).

### `weierstrassSigma`

**In plain words:** Weierstrass zeta and sigma for the lattice Z + Z tau.

**Call:** `m.f64.weierstrassSigma(zRe, zIm, tauRe, tauIm)` returns a `Complex`. `m.f32.weierstrassSigma` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zRe` | number | none | The real part of `z`. | A finite number. |
| `zIm` | number | none | The imaginary part of `z`. | A finite number. |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{re, im}`: the real part and the imaginary part, both numbers. 

**Errors:** Throws `EllipticModularError`. Limits and causes: tau follows reduce_tau; z finite; zeta lattice poles and nonfinite results return NoValue; sigma is zero on the lattice; f32 uses f64 intermediates. Correct the input so that it is in these limits.

**Example:**

```js
console.log(JSON.stringify(m.f64.weierstrassSigma(0.2, 0.1, 0.1, 1.2)));
// > {"re":0.20025126596874215,"im":0.09977013066702746}
```

**Method:** It uses these definitions: w=z/s; e=pi^2 E2(tau')/3; zeta=(e w+pi theta1'(pi w)/theta1(pi w))/s; sigma=s exp(e w^2/2) theta1(pi w)/(pi theta1'(0)).

### `reduceTau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:** `m.f64.reduceTau(tauRe, tauIm)` returns a `Reduced`. `m.f32.reduceTau` has the same call and works in single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tauRe` | number | none | The real part of `tau`. | A finite number. |
| `tauIm` | number | none | The imaginary part of `tau`. | A finite number. |

**Result:** A frozen object `{tau, a, b, c, d, eta_root}`. `tau` is a `Complex` object: the reduced point. `a`, `b`, `c` and `d` are whole numbers: the matrix. `eta_root` is a whole number from 0 to 23. A `Reduced` value. It holds the new `tau`, the whole numbers `a`, `b`, `c` and `d` of the matrix, and `eta_root`, a whole number from 0 to 23.

**Errors:** Throws `EllipticModularError`. Cause: `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type,. It also fails when the result is not a finite number of the type. Correct the input so that it is in the limits of the table.

**Example:**

```js
console.log(JSON.stringify(m.f64.reduceTau(0.2, 0.3)));
// > {"tau":{"re":0.4615384615384614,"im":2.3076923076923075},"a":2,"b":-1,"c":1,"d":0,"eta_root":23}
```

**Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### Curve functions

The curve functions work on `y^2 = x^3 + a x + b` with whole numbers `a` and `b`, over the prime field F_p with 5 <= p < 2^62. They have a double form on `m.f64` only: the same call on `m.f32` throws status 100 (`bad_call`). A 64-bit whole number keeps every digit: pass a `BigInt` (a number is accepted only when it is a safe integer, below 2^53) and read a `BigInt` back. A point is `{x, y}` as input, or `{infinity: true}`, and the result is `{infinity, x, y}` with `BigInt` coordinates. A list is an array. The module makes the work memory of the point count: the caller gives none. These functions are not constant time: do not use them for cryptography.

| Member | Inputs | Result |
| --- | --- | --- |
| `curveDiscriminant(a, b)` | whole numbers | `BigInt`, the exact discriminant -16 (4 A^3 + 27 B^2) |
| `curveJInvariant(a, b)` | whole numbers | number, the j-invariant |
| `curveJInvariantFraction(a, b)` | whole numbers | `{num, den}` of `BigInt`, reduced, `den` above 0 |
| `curveIsOnCurve(a, b, p, pt)` | whole numbers, point | boolean |
| `curveNeg(a, b, p, pt)`, `curveDouble(a, b, p, pt)` | whole numbers, point | point |
| `curveAdd(a, b, p, p1, p2)` | whole numbers, two points | point |
| `curveScalarMul(a, b, p, pt, k)` | whole numbers, point, `k` below 2^64 | point |
| `curvePointCount(a, b, p)`, `curvePointCountLegendre(a, b, p)`, `curvePointCountBsgs(a, b, p)` | whole numbers | `BigInt`, the number of points |
| `curvePointCountWorkLen(p)` | whole number | number of 64-bit work values that the module makes |
| `curveIsPrime(n)` | whole number below 2^64 | boolean, exact |
| `frobeniusTrace(p, count)` | whole numbers | `BigInt`, `p + 1 - count`, Hasse bound checked |
| `satoTateAngle(aP, p)` | whole numbers | number, `acos(aP / (2 sqrt p))` in radians |
| `eulerFactor(aP, p, good, s)` | whole numbers, boolean, number | number |
| `lCoefficients(ap, bad)` | array of whole numbers, array of booleans | array of `BigInt`, a(1) to a(n) |
| `lSeries(coeffs, s)` | array of whole numbers, number | `{value, tailBound}` (`tailBound` is `Infinity` when no bound is known) |
| `lValueAt1(coeffs, conductor, rootNumber)` | array, whole number, 1 or -1 | `{value, tailBound}` |

**Errors:** A call throws `EllipticModularError` with the code `invalid_input` and the name of the input when `p` is not a prime in range, a trace breaks the Hasse bound, a list has a wrong length, a whole number is out of range or a number is not a safe integer.

**Example:**

```js
const {num, den} = m.f64.curveJInvariantFraction(-16, 16);
console.log(m.f64.curveDiscriminant(-16, 16), num, den);
// > 151552n 110592n 37n
const p = 4611686018427387847n;
console.log(m.f64.curveIsPrime(p), m.f64.curvePointCountWorkLen(p) > 0);
// > true true
const pt = {x: 0n, y: 1n};
console.log(m.f64.curveScalarMul(1, 1, 101, pt, 2n).x);
// > 76n
const n = m.f64.curvePointCount(-16, 16, 5);
console.log(n, m.f64.frobeniusTrace(5, n));
// > 8n -2n
try {
  m.f64.curvePointCount(-16, 16, 15);
} catch (e) {
  console.log(e.code, e.input);
}
// > invalid_input p
```

## Errors

A failed call throws `EllipticModularError`.
It has the members `status`, `code`, `input` and `reason`.
`status` is the full C code, with the argument position.
`code` is the status name.
`input` names the argument.
`reason` is the detail text.

| Code | Number | Meaning |
| --- | --- | --- |
| `ok` | 0 | No error. |
| `invalid_input` | 1 | An argument is outside the limits. Correct the argument that `input` names. |
| `unsupported` | 2 | The module does not support this input. |
| `no_value` | 3 | The function has no value here. |
| `no_convergence` | 4 | The iteration did not settle. |
| `null_pointer` | 5 | Internal error. |
| `panic` | 6 | Internal error. |
| `unknown_error` | 7 | Internal error. |
| `bad_call` | 100 | An unknown name, a wrong argument count or a reserved function. |

A panic in the module is a `WebAssembly.RuntimeError`, not an `EllipticModularError`.
`STATUS` is exported with the same codes in capital letters, for example `STATUS.INVALID_INPUT`.

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change: the same arguments give the same result bits and the same errors.

A function with real inputs also takes a record `{value, stdDev}` for any argument, mixed with plain numbers.
Give one record for each measured input, in the order of the plain function.

```js
const lib = await load();
lib.f64.ellipk(0.5);                          // plain call
lib.f64.ellipk({value: 0.5, stdDev: 0.01});   // {value, stdDev, gradient, warnings, unavailable}
```

- The value of the uncertain result has the same bits as the plain result.
- The inputs count as independent. Where they are not, use the `gradient` of the result and your own correlation.
- A plain number counts as exact (`stdDev` 0).
- A `stdDev` that is negative, infinite or NaN gives an error that names `std_dev`.
- When the nominal value plus or minus 2 standard deviations leaves the range of an input, the result is complete and `warnings` names the input. The library also calls `console.warn`.
- An output that has no uncertain value is `null`; `unavailable` maps its name to the reason.
- An `Uncertain` object of the RiceMath uncertain library gives an error: its correlations would be lost.
- Functions with a Complex argument are not in scope (this library: real inputs only).

## Number types

Plain calls take JavaScript numbers and return double precision results through `m.f64`.
The existing `m.f32` calls use single precision. Both objects also expose names ending in
`F32`, `Ratio` and `I64` where the number-form list supports them.

`F32` rounds real inputs with `Math.fround` and returns single precision results.
Complex inputs and outputs round each component. Integer parameters keep their exact values.
A finite input that rounds to infinity is rejected by the underlying function.

```js
console.log(m.f64.ellipe(1));
// > 1
console.log(m.f64.ellipeF32(1));
// > 1
```

`Ratio` takes a `bigint` or an object with `bigint` fields `num` and `den` for each real
parameter. These can be mixed in one call. Each part must fit a signed 64-bit integer;
a zero denominator is an error. The current functions have rounded ratio results, returned
as numbers (or the usual result fields). The conversion rounds once to double precision.
A whole input with magnitude above 2^53 is an error, including 2^53 + 1.
`I64` is the integer-only form of the same conversion and takes `bigint` real parameters.
These forms use double precision even when called through `m.f32`.

```js
console.log(m.f64.ellipeRatio({num: 1n, den: 1n}));
// > 1
console.log(m.f64.ellipeRatio(1n));
// > 1
console.log(m.f64.ellipeI64(1n));
// > 1
```

For the complex Jacobi functions, only the real parameter `m` takes a ratio or integer;
the real and imaginary parts of `z` remain numbers. Complex-only functions have no ratio
or integer form, as recorded by `-` in the list. Existing curve integer inputs keep their
`bigint` or safe-number interface, and `curveJInvariantFraction` returns an exact
`{num, den}` with `bigint` parts. `lSeries` accepts an existing coefficient array and a
ratio or integer for `s`; its array is passed by the present binding without a new library
allocation. `lSeriesF32` rounds the double result fields. No new result buffer is needed.

The following listed functions have no number forms here because the numbered WASM ABI
has no entry for them: `theta1_tau`, `theta2_tau`, `theta3_tau`, `theta4_tau`,
`check_correlation`, `propagate_std_dev`, `near_limit`, `seam`, `require_slope`, `round_once`.
Use `thetaTauF32` for all four theta values together. The uncertainty helpers take records,
matrices or callbacks that the present scalar ABI cannot carry. `automorphyFactor` remains
reserved and has no number forms.

## Accuracy

The module was compared with the Rust library on every row of the test tables, in `f64` and in `f32`.
The results have the same bits.
The Rust library was compared with high-precision reference values.
The validation report of the repository gives the error of each function: the measured error divided by the machine epsilon times a scale.
The largest value in the report is 18140, for `jacobiCn` in `f64`.
The report is at https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json

## Release notes

- Unreleased: this page has a section for each function. The package has no other change.
- 0.1.1 (2026-12-12 on npm): the package `@ricemath/elliptic-modular` runs the WebAssembly module in `f64` and `f32`.
- 0.1.0 (2026-12-07): the functions were released in Rust only. There was no npm package.

The full list is at https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md

## Help

Report a problem or ask a question at https://github.com/ricemath/ricemath-elliptic-modular/issues

## Technical notes

- The package has no dependency. The wrapper is `elliptic-modular.js` and its types are in `elliptic-modular.d.ts`.
- The gate runs `wasm/tests/replay.mjs`, which compares every result bit with the native Rust output.
- The gate runs `wasm/tests/readme.mjs`, which runs each example of this page and compares its output with the `// >` lines.
- The full maintainer document is at https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/wasm.md

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
