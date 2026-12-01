# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `oracle.py` | Every function of the plan in mpmath: route O (the mpmath functions, or the stated series at 60 digits) and route S (an independent second calculation), the reduction rule of `src/modular_group.rs` on exact values, and the scales of the bounds (derivatives by mpmath). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, with the input rules and errors. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | Writes `values.tsv`, `reduce.tsv` (each with an `_f32` twin) and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle differ on where a function has a value or on its error, or when the reduction matrix of the mirror differs from the oracle on a point far from the boundary. Route X comes from `scipy.special`. Set `GEN_TRACE=1` to print each row as it is made. |

Run from the repository root (about 40 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `oracle.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) to add interior grid points while retaining the original samples and applying the same oracle checks and tolerance rules.
For K > 1, `--out DIR` is required and must be outside `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out /tmp/elliptic-dense`; each output header records the density.
