# Excel Office.js add-in

The add-in supplies `ELLIPTIC` custom functions through the WebAssembly wrapper.
See the [Excel guide](../docs/excel.md) for installation, formulas and examples.

## C API coverage limits

These C functions cannot be called through the current WebAssembly boundary:

| C function          | Technical reason                                                                                                                              |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `automorphy_factor` | The wrapper's `automorphyFactor` entry is reserved, accepts no reduced-record argument and returns `BAD_CALL` (100).                          |
| `reduce_max_steps`  | The WebAssembly ABI and wrapper expose no reduction-step limit accessor or constant. The C `size_t` accessor cannot be called from Office.js. |
| `theta_q_max`       | The WebAssembly ABI and wrapper expose no theta nome limit accessor or constant. The C `double` accessor cannot be called from Office.js.     |

The [language coverage table](../docs/language-coverage.md) records these reasons.
`REDUCE_TAU` still returns its seven numeric values as a row of cells.
The add-in obtains mathematical results from the module; it does not duplicate
its reduction algorithm or its numerical limits in TypeScript.

Run the coverage regression test from the repository root:

```sh
node --experimental-strip-types --test excel/tests/language-coverage.test.ts
```

## C table adapters

`ellipk_batch`, `ellipe_batch`, `nome_batch` and `parameter_from_nome_batch`
are C adapters for caller-owned double input/output buffers, explicit lengths and a
first-error index. Worksheet functions return cell values and cannot accept that C
buffer contract. Use `ELLIPTIC.ELLIPK`, `ELLIPTIC.ELLIPE`, `ELLIPTIC.NOME` and
`ELLIPTIC.PARAMETER_FROM_NOME` for each cell or range element. Rust, C and Python
provide the table adapters described in [the benchmark page](../docs/benchmarks.md).
