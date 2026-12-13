# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S: `ellipk`, `ellipe`, `qfrom`, `mfrom`, `ellipfun`, `ellipf`, `jtheta`, `kleinj`, `eta`, `agm`, `diff`), imported by `tools/oracle/oracle.py`; source not read |
| scipy (`scipy.special`) | 1.16.3 | BSD-3-Clause | documentation | route X values (`ellipk`, `ellipe`, `ellipj`); source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| NIST Digital Library of Mathematical Functions, chapters 19 to 23 | as published | not code | text | named by the plan as a source of the definitions; not read for the seed (`read: none`) |

The Rust code is written new from the mathematical definitions (the AGM form of the complete elliptic
integrals, the descending Landen transformation, the addition formulas of the Jacobi functions, the theta
series and their quasi-periodicity, the q-series of the Eisenstein series, the eta product and the
transformations under the modular group). No upstream code is ported. The code of mpmath and scipy was not
read and is not written from memory.

There is no independent elliptic-function package among the validation routes other than mpmath and scipy.
Route S of the generator (a second calculation in mpmath that does not use the same mpmath function) takes
that place.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL
and any other GPL or LGPL code. Their existence may be named;
their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of mpmath or of scipy while writing this repository. Nothing was downloaded.


## Citation read states

These records name definitions and reference-value sources. They do not claim source text was read.
The specifications keep the function-level records.

| Source | Locator | Read | Use |
|---|---|---|---|
| NIST Digital Library of Mathematical Functions | Chapters 19, 20, 22, 23 and 27 as named in the specifications; locator missing | none | Named definitions only; text not read. |
| Standard mathematical definitions | missing | none | AGM, descending Landen, Jacobi addition and imaginary transformations, theta-null formulas and quasi-periodicity, modular reduction, eta product and Eisenstein q-series. |
| mpmath 1.3.0 | ellipk, ellipe, qfrom, mfrom, ellipfun, ellipf, jtheta, kleinj, eta | none | Reference values and generator cross-checks only; source text not read. |
| scipy.special 1.16.3 | ellipk, ellipe, ellipj | none | Reference values only; source text not read. |
| NumPy 2.3.5 | missing | none | Float mirror for tolerance factors; no source-text citation. |
