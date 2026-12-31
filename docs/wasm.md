# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-elliptic-modular-wasm`) builds a WebAssembly
module with a plain C ABI. It has no import and does not use `wasm-bindgen`. It calls the core
functions of this crate, and it uses the error codes and the detail struct of the C library `capi/`.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, the calls of `complete` and `jacobi` | done |
| 2 | Calls of complex Jacobi, nome, theta, eta and modular functions | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | This document in full, and the example | done |

## Install from npm

Install version 0.1.2 from npm:

```sh
npm install @ricemath/elliptic-modular
```

Use Node 22 or later.
The npm page is https://www.npmjs.com/package/@ricemath/elliptic-modular.
If the registry does not have this version, build it from the source:

## Build

The owner installs the target once with `rustup target add wasm32-unknown-unknown`.
From the repository root, build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-elliptic-modular-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm`.
The gate also copies it to `target/wasm/elliptic-modular.wasm`.

## Use from Node

Use Node 22 or later. Read the module bytes and pass them to `load`:

```js
import {readFile} from "node:fs/promises";
import {load} from "./wasm/js/elliptic-modular.js";

const bytes = await readFile("target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm");
const module = await load(bytes);
console.log(module.f64.ellipk(0.5));
```

Save this snippet as an `.mjs` file in the repository root, or use it with
`node --input-type=module`. The wrapper accepts bytes rather than a path.
The runnable [example](../wasm/js/example.mjs) reads the path from `process.argv[2]`:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm
```

## Rules

- Use one instance per thread. Calls replace the instance's argument list,
  result list and error record; do not share that mutable state between threads.
- The module import list is empty (`[]`): no WASI, JavaScript math imports or
  `wasm-bindgen`. The wrapper has no imports or dependencies; the Node example
  uses only the Node standard library and the wrapper.
- Both precisions accept and return JavaScript numbers. An `f32` call rounds
  each input inside the module, computes in `f32`, then widens results to `f64`.
- The argument list limit is 16,777,216 scalar values. A larger list gives
  `bad_call` (status 100). Complex values use two scalar slots.
- A panic traps and becomes a `WebAssembly.RuntimeError`; it is not caught as
  an `EllipticModularError`. Normal domain errors provide `status`, `code`,
  `input` and `reason` in `EllipticModularError`.
- The JavaScript package `@ricemath/elliptic-modular` is available from npm. Build
  the WebAssembly module from this repository.

## Module ABI

All numbers are little-endian. An address is a `u32` offset in the linear memory of the module.
Arguments and results are `f64`. The `f32` call rounds each argument to `f32`, calls the `f32`
core function and widens the result to `f64`.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_elliptic_wasm_args(count) -> u32` | Set the argument list to `count` zeros; return the address of the first value, or 0 if `count` is above 16777216. |
| `rm_elliptic_wasm_call(function) -> i32` | Call function number `function` in `f64`; return the status. |
| `rm_elliptic_wasm_call_f32(function) -> i32` | The same in `f32`. |
| `rm_elliptic_wasm_result_ptr() -> u32` | Address of the first result value. |
| `rm_elliptic_wasm_result_len() -> u32` | Number of result values. |
| `rm_elliptic_wasm_error_ptr() -> u32` | Address of the error record of the last call. |
| `rm_elliptic_wasm_function_count() -> u32` | Number of function numbers. |
| `rm_elliptic_wasm_function_name(function) -> u32` | Address of the null-terminated name; 0 for an unknown number. |
| `rm_elliptic_wasm_status_name(status) -> u32` | Address of the null-terminated status name. |
| `rm_elliptic_wasm_version() -> u32` | Address of the null-terminated crate version. |

Call order: `args(n)`, write `n` values at the returned address, `call(function)`, then read the
status. After status 0 read `result_len` values at `result_ptr`. A call replaces the result list
and the error record. Memory can grow in a call, so read the addresses after the call.

Record layout: the error record is `RmEllipticErrorDetail` of `docs/c-api.md`, with the code,
the set bits, the numbers, `field` (32 bytes) and `reason` (128 bytes).

Status codes: 0 is success. A core error gives its C code (kind in the low 8 bits, `256 *
(position + 1)` for a named argument; the position is that of the argument in the list below).
100 (`bad_call`) is a wrong count, an unknown number, a function that a later part adds, or a
list above 16777216 values; the result list is empty.

Function numbers: 0 to 27 follow the export lines of `capi/src/lib.rs`; 28 and up are core
functions that have no C export, in module order. The module has 73 numbers: 54 numbers of the core, then 19 numbers (54 to 72) of the curve functions.
Number 27 (`automorphy_factor`) remains reserved and gives
status 100. Complex values occupy consecutive real and imaginary slots. Named error positions
refer to these scalar slots: `m` in a complex Jacobi call is position 2; `q` or `tau`
in a two-complex-argument call starts at position 2. Matrix entries and the eta-root index
are returned as exactly representable numbers in both precisions.

| No. | Function | Arguments | Results |
| --- | --- | --- | --- |
| 0 | `ellipk` | m | 1 |
| 1 | `ellipe` | m | 1 |
| 2 | `nome` | m | 1 |
| 3 | `parameter_from_nome` | q | 1 |
| 4 | `jacobi_sn` | u, m | 1 |
| 5 | `jacobi_cn` | u, m | 1 |
| 6 | `jacobi_dn` | u, m | 1 |
| 7 | `jacobi_am` | u, m | 1 |
| 8 | `jacobi_sn_cn_dn` | u, m | 3 (sn, cn, dn) |
| 9 | `jacobi_sn_complex` | z.re, z.im, m | 2 (re, im) |
| 10 | `jacobi_cn_complex` | z.re, z.im, m | 2 (re, im) |
| 11 | `jacobi_dn_complex` | z.re, z.im, m | 2 (re, im) |
| 12 | `jacobi_sn_cn_dn_complex` | z.re, z.im, m | 6 (sn.re, sn.im, cn.re, cn.im, dn.re, dn.im) |
| 13 | `theta1` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 14 | `theta2` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 15 | `theta3` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 16 | `theta4` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 17 | `dedekind_eta` | tau.re, tau.im | 2 (re, im) |
| 18 | `eisenstein_e4` | tau.re, tau.im | 2 (re, im) |
| 19 | `eisenstein_e6` | tau.re, tau.im | 2 (re, im) |
| 20 | `modular_discriminant` | tau.re, tau.im | 2 (re, im) |
| 21 | `klein_j` | tau.re, tau.im | 2 (re, im) |
| 22 | `weierstrass_g2` | tau.re, tau.im | 2 (re, im) |
| 23 | `weierstrass_g3` | tau.re, tau.im | 2 (re, im) |
| 24 | `weierstrass_p` | z.re, z.im, tau.re, tau.im | 2 (re, im) |
| 25 | `weierstrass_p_prime` | z.re, z.im, tau.re, tau.im | 2 (re, im) |
| 26 | `reduce_tau` | tau.re, tau.im | 7 (tau.re, tau.im, a, b, c, d, eta_root) |
| 28 | `carlson_rf` | x, y, z | 1 |
| 29 | `carlson_rd` | x, y, z | 1 |
| 30 | `carlson_rc` | x, y | 1 |
| 31 | `ellipf` | phi, m | 1 |
| 32 | `ellipe_incomplete` | phi, m | 1 |
| 33 | `carlson_rj` | x, y, z, p | 1 |
| 34 | `carlson_rg` | x, y, z | 1 |
| 35 | `ellippi` | n, m | 1 |
| 36 | `ellippi_incomplete` | n, phi, m | 1 |
| 37 | `jacobi_sn_cn_dn_any_m` | u, m | 3 (sn, cn, dn) |
| 38 | `jacobi_sn_any_m` | u, m | 1 |
| 39 | `jacobi_cn_any_m` | u, m | 1 |
| 40 | `jacobi_dn_any_m` | u, m | 1 |
| 41 | `jacobi_arcsn` | x, m | 1 |
| 42 | `jacobi_arccn` | x, m | 1 |
| 43 | `jacobi_arcdn` | x, m | 1 |
| 44 | `jacobi_epsilon` | u, m | 1 |
| 45 | `jacobi_zeta` | u, m | 1 |
| 46 | `eisenstein_e2` | tau.re, tau.im | 2 (re, im) |
| 47 | `theta1_prime` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 48 | `theta2_prime` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 49 | `theta3_prime` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 50 | `theta4_prime` | z.re, z.im, q.re, q.im | 2 (re, im) |
| 51 | `theta_tau` | z.re, z.im, tau.re, tau.im | 8 (theta1.re, theta1.im, ..., theta4.re, theta4.im) |
| 52 | `weierstrass_zeta` | z.re, z.im, tau.re, tau.im | 2 (re, im) |
| 53 | `weierstrass_sigma` | z.re, z.im, tau.re, tau.im | 2 (re, im) |

## JavaScript wrapper

`wasm/js/elliptic-modular.js` is an ES module for Node 22 and browsers, with no
imports, fetching or dependencies. Its exports are frozen `STATUS`,
`EllipticModularError`, and async `load(source)`. The private package metadata
points to this module and the hand-written `elliptic-modular.d.ts` declarations.

`load` accepts an `ArrayBuffer`, a typed array (respecting its offset and length),
a `DataView`, or a compiled `WebAssembly.Module`. Supply the bytes yourself;
the wrapper performs no network access. The returned frozen object has exactly
`version`, `exports` (raw instance exports), `functionNames` (frozen names in module
order), `f64`, and `f32`. Each precision has `call(name, args)` returning a frozen
array of scalar results, plus the following members. Numbers are looked up by
name in `functionNames`; no numbered dispatch table is copied into JavaScript.

All member arguments are JavaScript numbers in the listed order. Complex inputs
use two scalar arguments. Complex results are frozen `{re, im}` objects;
`triple` is `{sn, cn, dn}`; `complexTriple` has complex values in those fields;
`reduced` is `{tau, a, b, c, d, eta_root}` with complex `tau`; `theta` is a frozen
array of four complex values in theta1 through theta4 order. Nested objects are
also frozen. `real` is a number. Both precisions return JavaScript numbers;
f32 rounding happens inside the module. `reserved` always throws status 100.

| Member | Module function | Arguments | Result |
| --- | --- | --- | --- |
| `ellipk` | `ellipk` | m | real |
| `ellipe` | `ellipe` | m | real |
| `nome` | `nome` | m | real |
| `parameterFromNome` | `parameter_from_nome` | q | real |
| `jacobiSn` | `jacobi_sn` | u, m | real |
| `jacobiCn` | `jacobi_cn` | u, m | real |
| `jacobiDn` | `jacobi_dn` | u, m | real |
| `jacobiAm` | `jacobi_am` | u, m | real |
| `jacobiSnCnDn` | `jacobi_sn_cn_dn` | u, m | triple |
| `jacobiSnComplex` | `jacobi_sn_complex` | zRe, zIm, m | complex |
| `jacobiCnComplex` | `jacobi_cn_complex` | zRe, zIm, m | complex |
| `jacobiDnComplex` | `jacobi_dn_complex` | zRe, zIm, m | complex |
| `jacobiSnCnDnComplex` | `jacobi_sn_cn_dn_complex` | zRe, zIm, m | complexTriple |
| `theta1` | `theta1` | zRe, zIm, qRe, qIm | complex |
| `theta2` | `theta2` | zRe, zIm, qRe, qIm | complex |
| `theta3` | `theta3` | zRe, zIm, qRe, qIm | complex |
| `theta4` | `theta4` | zRe, zIm, qRe, qIm | complex |
| `dedekindEta` | `dedekind_eta` | tauRe, tauIm | complex |
| `eisensteinE4` | `eisenstein_e4` | tauRe, tauIm | complex |
| `eisensteinE6` | `eisenstein_e6` | tauRe, tauIm | complex |
| `modularDiscriminant` | `modular_discriminant` | tauRe, tauIm | complex |
| `kleinJ` | `klein_j` | tauRe, tauIm | complex |
| `weierstrassG2` | `weierstrass_g2` | tauRe, tauIm | complex |
| `weierstrassG3` | `weierstrass_g3` | tauRe, tauIm | complex |
| `weierstrassP` | `weierstrass_p` | zRe, zIm, tauRe, tauIm | complex |
| `weierstrassPPrime` | `weierstrass_p_prime` | zRe, zIm, tauRe, tauIm | complex |
| `reduceTau` | `reduce_tau` | tauRe, tauIm | reduced |
| `automorphyFactor` | `automorphy_factor` | none | reserved |
| `carlsonRf` | `carlson_rf` | x, y, z | real |
| `carlsonRd` | `carlson_rd` | x, y, z | real |
| `carlsonRc` | `carlson_rc` | x, y | real |
| `ellipf` | `ellipf` | phi, m | real |
| `ellipeIncomplete` | `ellipe_incomplete` | phi, m | real |
| `carlsonRj` | `carlson_rj` | x, y, z, p | real |
| `carlsonRg` | `carlson_rg` | x, y, z | real |
| `ellippi` | `ellippi` | n, m | real |
| `ellippiIncomplete` | `ellippi_incomplete` | n, phi, m | real |
| `jacobiSnCnDnAnyM` | `jacobi_sn_cn_dn_any_m` | u, m | triple |
| `jacobiSnAnyM` | `jacobi_sn_any_m` | u, m | real |
| `jacobiCnAnyM` | `jacobi_cn_any_m` | u, m | real |
| `jacobiDnAnyM` | `jacobi_dn_any_m` | u, m | real |
| `jacobiArcsn` | `jacobi_arcsn` | x, m | real |
| `jacobiArccn` | `jacobi_arccn` | x, m | real |
| `jacobiArcdn` | `jacobi_arcdn` | x, m | real |
| `jacobiEpsilon` | `jacobi_epsilon` | u, m | real |
| `jacobiZeta` | `jacobi_zeta` | u, m | real |
| `eisensteinE2` | `eisenstein_e2` | tauRe, tauIm | complex |
| `theta1Prime` | `theta1_prime` | zRe, zIm, qRe, qIm | complex |
| `theta2Prime` | `theta2_prime` | zRe, zIm, qRe, qIm | complex |
| `theta3Prime` | `theta3_prime` | zRe, zIm, qRe, qIm | complex |
| `theta4Prime` | `theta4_prime` | zRe, zIm, qRe, qIm | complex |
| `thetaTau` | `theta_tau` | zRe, zIm, tauRe, tauIm | theta |
| `weierstrassZeta` | `weierstrass_zeta` | zRe, zIm, tauRe, tauIm | complex |
| `weierstrassSigma` | `weierstrass_sigma` | zRe, zIm, tauRe, tauIm | complex |

Memory views are created after export calls, including argument allocation and
result allocation, so memory growth cannot leave a cached, detached view.
Results are copied out and remain valid after later calls or memory growth.
An unknown `call` name throws locally without calling any module export.

`EllipticModularError extends Error` has `status` (the full C code, including
argument position), `code` (the module status name, such as `invalid_input`),
`input` (the detail record field), and `reason` (the detail text). Unknown names,
wrong argument counts and reserved functions use `STATUS.BAD_CALL` (100).

```js
import {load, EllipticModularError} from "./wasm/js/elliptic-modular.js";
// bytes is an ArrayBuffer or typed array supplied by the caller.
const m = await load(bytes);
console.log(m.f64.ellipk(0.5));
console.log(m.f32.jacobiSnCnDn(0.3, 0.5));
try { m.f64.ellipk(2); } catch (e) {
  if (e instanceof EllipticModularError) console.log(e.status, e.code, e.input, e.reason);
  else throw e;
}
```

From the repository root, these Node checks prove values, error details and
member/declaration parity against the built module (each runs in under a minute):

```sh
node --input-type=module -e 'import {readFileSync} from "node:fs"; import {load} from "./wasm/js/elliptic-modular.js"; const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm")); console.log(m.f64.ellipk(0.5), m.f64.ellipe(0.5));'
node --input-type=module -e 'import {readFileSync} from "node:fs"; import assert from "node:assert/strict"; import {load,EllipticModularError} from "./wasm/js/elliptic-modular.js"; const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm")); for (const [name,args,status,input] of [["ellipk",[2],257,"m"],["missing",[],100,""]]) { assert.throws(() => m.f64.call(name,args), e => e instanceof EllipticModularError && e.status === status && e.input === input); } console.log("error details: PASS");'
node --input-type=module -e 'import {readFileSync} from "node:fs"; import assert from "node:assert/strict"; import {load} from "./wasm/js/elliptic-modular.js"; const m = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_elliptic_modular_wasm.wasm")); const d = readFileSync("wasm/js/elliptic-modular.d.ts","utf8").split("export interface Functions {")[1].split("\n}")[0]; assert.deepEqual([...d.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort()); console.log("Functions parity: PASS");'
```

## Numbers with an uncertainty

Plain calls do not change. The module has the extra export `rm_elliptic_wasm_propagate(function)`:
the argument list is the values, then the standard deviations, then an optional correlation matrix.
The result list has, for each output, the value, the standard deviation, a note and the gradient.
The JavaScript wrapper accepts `{value, stdDev}` records and builds this call; see `wasm/js/README.md`.

```js
lib.f64.ellipk(0.5);                          // plain call
lib.f64.ellipk({value: 0.5, stdDev: 0.01});   // uncertain call
```

The inputs count as independent. Use the `gradient` of the result when they are not.
## Tests and proof of equal bits

Given Node and the `wasm32-unknown-unknown` target, `nice -n 10 tools/gate.sh`
builds the release module in `target/wasm/elliptic-modular.wasm`, runs
`wasm/tests/check-types.mjs`, writes the native example output to
`target/wasm/fixture_results.tsv`, and runs `wasm/tests/replay.mjs` on it.
The checks print `types check:` and `wasm replay:` on success. Without Node
or the target this step prints `SKIPPED:`; the other gate checks still run.

The native `wasm/examples/fixture_results.rs` includes all 22 fixture tables:
`values`, `reduce`, and the nine `tests/data/` tables, each in both precisions.
The 4,580 source rows produce 5,546 replay records. Each source row is replayed;
rows with several function results expand into
separate calls so all 53 callable function numbers have coverage in both types.
The reserved `automorphy_factor` number is checked separately for status 100.
The example rejects unexpected success, an incorrect error kind or input field,
and every `BadCall`. It emits tab-separated `R` records: precision, function
number, source table and line, comma-separated argument bits, result bits,
status, and detail field (`-` for an empty list or field). Each number occupies
16 hexadecimal digits of the transported f64, including widened f32 values.
The last line is `END <count>`.

The Node replay checks an empty module import list and compares status, every
result bit (including NaN bits), and the detail input field with native Rust.
It rejects missing function coverage, missing or inconsistent `END`, and prints
at most 20 differences before failing. Three named members (`ellipk`, `theta3`,
and `reduceTau`) are also compared with `call` in both precisions.
The type check compares source value exports with runtime exports and value
declarations, the `Functions` members with both runtime precision objects,
and private package metadata with the absence of dependencies.

## Example

[wasm/js/example.mjs](../wasm/js/example.mjs) prints five members from different
modules and one error. Every printed number comes from the module; the Jacobi
line uses f32 and the other calls use f64. The gate runs this script and
compares its output byte for byte with the following block. Without Node or
the target, the example step reports `SKIPPED:`.

<!-- expected output of wasm/js/example.mjs -->
```text
ellipk: 1.8540746773013717
nome: 0.04321391826377225
jacobiSnCnDn f32: {"sn":0.2934127449989319,"cn":0.9559858441352844,"dn":0.9782404899597168}
theta3: {"re":1.1880593789100358,"im":-0.01573971879464602}
reduceTau: {"tau":{"re":0.4615384615384614,"im":2.3076923076923075},"a":2,"b":-1,"c":1,"d":0,"eta_root":23}
ellipk error: status=257 code=invalid_input input=m reason=outside the domain of the function
```

## Curves over a prime field

The module has the 19 functions of the curve module as the numbers 54 to 72, in this order: `curve_discriminant`, `curve_j_invariant`, `curve_j_invariant_fraction`, `curve_is_on_curve`, `curve_neg`, `curve_add`, `curve_double`, `curve_scalar_mul`, `curve_point_count`, `curve_point_count_legendre`, `curve_point_count_bsgs`, `curve_point_count_work_len`, `curve_is_prime`, `frobenius_trace`, `sato_tate_angle`, `euler_factor`, `l_coefficients`, `l_series` and `l_value_at_1`. The JavaScript package has them as `curveDiscriminant`, `curveJInvariant` and so on (see `wasm/js/README.md`, section "Curve functions"). The curve is `y^2 = x^3 + a x + b` with whole numbers `a` and `b`, over F_p with a prime 5 <= p < 2^62. These functions are not constant time: do not use them for cryptography.

**Wire format.** Arguments and results are still `f64`, so a 64-bit whole number takes two values: the high 32 bits and the low 32 bits of its two's complement form, each an exact `f64`. The JavaScript package makes and reads these pairs with `BigInt`, so every digit is kept.

| Kind | Values | Layout |
| --- | --- | --- |
| 64-bit whole number | 2 | high 32 bits, low 32 bits |
| flag (`good`, `bad`) | 1 | 0 or 1 |
| point | 5 | infinity (0 or 1), x (2 values), y (2 values) |
| 128-bit result | 4 | four 32-bit words, the highest first |

| Number | Arguments (values) | Result (values) |
| --- | --- | --- |
| 54 | a, b (4) | discriminant (4) |
| 55 | a, b (4) | j-invariant (1) |
| 56 | a, b (4) | numerator (4), denominator (4) |
| 57 | a, b, p, point (11) | 0 or 1 (1) |
| 58, 60 | a, b, p, point (11) | point (5) |
| 59 | a, b, p, point, point (16) | point (5) |
| 61 | a, b, p, point, k (13) | point (5) |
| 62, 63, 64 | a, b, p (6) | count (2) |
| 65 | p (2) | number of work values (1) |
| 66 | n (2) | 0 or 1 (1) |
| 67 | p, count (4) | trace (2) |
| 68 | a_p, p (4) | angle (1) |
| 69 | a_p, p, good, s (6) | factor (1) |
| 70 | n traces (2 n), n flags (n) | n coefficients (2 n) |
| 71 | s (1), n coefficients (2 n) | value, tail bound (2) |
| 72 | conductor (2), root number (1), n coefficients (2 n) | value, tail bound (2) |

The module makes the work memory of the point count itself (numbers 62 and 64): the caller gives none. The curve functions have a double form only; `rm_elliptic_wasm_call_f32` returns status 100 for the numbers 54 to 72. The error record is the same as for the other functions: an invalid input has status 1 and the name of the input. The test `wasm/tests/curve.mjs` replays `tests/data/curve.tsv` (read in place) with the tolerances of the Rust tests and tests one invalid input for each function.

