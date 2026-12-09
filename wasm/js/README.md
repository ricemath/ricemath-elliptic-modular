# @ricemath/elliptic-modular

This package calculates elliptic integrals, Jacobi elliptic functions, theta functions and modular functions.
Every number comes from the packaged `elliptic-modular.wasm` file.
The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/elliptic-modular
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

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

## Example (browser)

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
Both have the same functions.
Each function name is a member of `Functions` in `elliptic-modular.d.ts`.

| Function or group | Meaning |
| --- | --- |
| `call(name, args)` | Calls a module function by its name. Returns an array of numbers. |
| `ellipk`, `ellipe`, `ellipf`, `ellipeIncomplete`, `ellippi`, `ellippiIncomplete` | Complete and incomplete elliptic integrals. |
| `carlsonRf`, `carlsonRd`, `carlsonRc`, `carlsonRj`, `carlsonRg` | Carlson symmetric integrals. |
| `nome`, `parameterFromNome` | Nome from the parameter m, and the reverse. |
| `jacobiSn`, `jacobiCn`, `jacobiDn`, `jacobiAm`, `jacobiSnCnDn` | Jacobi functions of a real argument. |
| `jacobiSnAnyM`, `jacobiCnAnyM`, `jacobiDnAnyM`, `jacobiSnCnDnAnyM` | Jacobi functions for any real m. |
| `jacobiSnComplex`, `jacobiCnComplex`, `jacobiDnComplex`, `jacobiSnCnDnComplex` | Jacobi functions of a complex argument. |
| `jacobiArcsn`, `jacobiArccn`, `jacobiArcdn` | Inverse Jacobi functions. |
| `jacobiEpsilon`, `jacobiZeta` | Jacobi epsilon and zeta functions. |
| `theta1`, `theta2`, `theta3`, `theta4` | Theta functions of z and the nome q. |
| `theta1Prime`, `theta2Prime`, `theta3Prime`, `theta4Prime` | Derivatives of the theta functions. |
| `thetaTau` | The four theta values for z and tau. |
| `dedekindEta`, `eisensteinE2`, `eisensteinE4`, `eisensteinE6`, `modularDiscriminant`, `kleinJ` | Modular functions of tau. |
| `weierstrassG2`, `weierstrassG3`, `weierstrassP`, `weierstrassPPrime`, `weierstrassZeta`, `weierstrassSigma` | Weierstrass invariants and functions. |
| `reduceTau` | Reduces tau to the fundamental domain. |
| `automorphyFactor` | Reserved. Always throws status 100. |

The package also exports `STATUS` (the status codes) and `EllipticModularError`.

## Errors

A failed call throws `EllipticModularError`.
It has the members `status`, `code`, `input` and `reason`.
`status` is the full C code, with the argument position.
`code` is the status name.
`input` names the argument.
`reason` is the detail text.

| Code | Number |
| --- | --- |
| `ok` | 0 |
| `invalid_input` | 1 |
| `unsupported` | 2 |
| `no_value` | 3 |
| `no_convergence` | 4 |
| `null_pointer` | 5 |
| `panic` | 6 |
| `unknown_error` | 7 |
| `bad_call` | 100 |

An unknown name, a wrong argument count or a reserved function gives `bad_call` (100).
A panic in the module is a `WebAssembly.RuntimeError`, not an `EllipticModularError`.

## Numbers and accuracy

All arguments and results are JavaScript numbers.
A complex input uses two arguments: the real part, then the imaginary part.
A complex result is a frozen object `{re, im}`.
Angles `phi` are in radians.
`f64` computes in double precision.
`f32` rounds each input to single precision, computes in single precision and widens the result.
Use one module instance for each thread.
The package gives no accuracy guarantee in this file.
The validation report of the repository gives the measured errors.

## Documentation

Read the full documentation at https://github.com/ricemath/ricemath-elliptic-modular/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option.
See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
