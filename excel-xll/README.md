# Excel XLL add-in

The native Windows add-in exposes the floating-point C functions through
`ELLIPTIC` worksheet calls. See [the guide](../docs/excel-xll.md) for installation,
number shapes, errors, and the function table.

The metadata calls take no arguments:

| Worksheet call | Result |
| --- | --- |
| `ELLIPTIC.THETA_Q_MAX()` | Direct theta-series nome modulus limit from the C library. |
| `ELLIPTIC.REDUCE_MAX_STEPS()` | Modular reduction iteration limit from the C library. |
| `ELLIPTIC.VERSION()` | C library version as text. |

The curve functions require exact 64-bit integer inputs. The XLL uses binary64
number cells, which cannot preserve the full C integer domain; it has no exact
integer text encoding. Exact discriminants and fractions also need 128-bit
results. Use the C API or the Office.js integer interface for those calls.
`automorphy_factor` needs a `Reduced` record, for which this worksheet ABI has
no input shape. Compute `c * tau + d` using the matrix from `REDUCE_TAU` instead.
[Language coverage](../docs/language-coverage.md) lists each excluded function.

The harness in `tests/harness.c` verifies registrations and compares the three
metadata calls with their C getters. `tests/replay.c` replays numerical fixture
results, and `tests/docs.c` checks the guide's function table and examples.

## C table adapters

`ellipk_batch`, `ellipe_batch`, `nome_batch` and `parameter_from_nome_batch`
are C adapters for caller-owned double input/output buffers, explicit lengths and a
first-error index. Worksheet functions return cell values and cannot accept that C
buffer contract. Use `ELLIPTIC.ELLIPK`, `ELLIPTIC.ELLIPE`, `ELLIPTIC.NOME` and
`ELLIPTIC.PARAMETER_FROM_NOME` for each cell or range element. Rust, C and Python
provide the table adapters described in [the benchmark page](../docs/benchmarks.md).
