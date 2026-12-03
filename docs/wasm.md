# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (`ricemath-elliptic-modular-wasm`, not published) builds a WebAssembly
module with a plain C ABI. It has no import and does not use `wasm-bindgen`. It calls the core
functions of this crate, and it uses the error codes and the detail struct of the C library `capi/`.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, the calls of `complete` and `jacobi` | done |
| 2 | The other calls | open |
| 3 | JavaScript wrapper | open |
| 4 | Gate step: types check and fixture replay | open |
| 5 | This document in full, and the example | open |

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
functions that have no C export, in module order. The module has 46 numbers; part 2 adds the
other calls (the numbers 2, 3 and 9 to 27 give status 100 until then).

| No. | Function | Arguments | Results |
| --- | --- | --- | --- |
| 0 | `ellipk` | m | 1 |
| 1 | `ellipe` | m | 1 |
| 4 | `jacobi_sn` | u, m | 1 |
| 5 | `jacobi_cn` | u, m | 1 |
| 6 | `jacobi_dn` | u, m | 1 |
| 7 | `jacobi_am` | u, m | 1 |
| 8 | `jacobi_sn_cn_dn` | u, m | 3 (sn, cn, dn) |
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
