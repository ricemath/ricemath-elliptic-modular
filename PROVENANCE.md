# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S: `ellipk`, `ellipe`, `qfrom`, `mfrom`, `ellipfun`, `ellipf`, `jtheta`, `kleinj`, `eta`, `agm`, `diff`), imported by `tools/oracle/oracle.py`; source not read |
| scipy (`scipy.special`) | 1.16.3 | BSD-3-Clause | documentation | route X values (`ellipk`, `ellipe`, `ellipj`); source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| NIST Digital Library of Mathematical Functions, chapters 19 to 23 | as published | not code | text | source of definitions (facts and formulas only; no text is copied). Planned reading of sections 19.2, 19.8, 19.16, 19.25, 20.2, 20.4, 20.7, 20.9, 22.2, 22.5, 22.6, 22.8, 22.15 to 22.17, 22.20, 23.2, 23.6, 23.9, 23.10, 23.15, 23.18 and 27.14. Date of the reading: none yet. On 2026-12-24 dlmf.nist.gov was not an allowed host, so no page was read and every DLMF citation stays `read: none` |
| Silverman, The Arithmetic of Elliptic Curves, 2nd ed. 2009; Cohen, A Course in Computational Algebraic Number Theory, 1993; Schoof, Math. Comp. 44, 1985 | as published | not code | not read | named in `spec/curve.yaml` with `read: via` (the formulas come from the work description); no text was opened |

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

## Citations

The specifications in `spec/` record each citation with its source, locator and read state.
All citations record `read: none` at this time. These citations do not claim that the source text was read.

| Source | Used for | Locator | Read |
|---|---|---|---|
| NIST Digital Library of Mathematical Functions, chapters 19, 20, 22, 23 and 27 as the specs name them | definitions | missing | none |
| Standard AGM, descending Landen, Jacobi addition and imaginary transformations, theta-null formulas and quasi-periodicity, modular reduction, eta product and Eisenstein q-series | named mathematical definitions | missing | none |
| mpmath 1.3.0 (BSD-3-Clause): ellipk, ellipe, qfrom, mfrom, ellipfun, ellipf, jtheta, kleinj and eta | reference values and generator cross-checks only | missing | none |
| scipy.special 1.16.3 (BSD-3-Clause): ellipk, ellipe and ellipj | reference values only | missing | none |
| NumPy 2.3.5 (BSD-3-Clause) | float mirror for tolerance factors; a role, not a source-text citation | not applicable | none |

Licence: **MIT OR Apache-2.0**, as `Cargo.toml` declares. See `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |

### DLMF: not yet checked at the source

The 21 specs `dedekind_eta`, `eisenstein`, `eisenstein_e2`, `ellipe`, `ellipk`, `incomplete`, `jacobi`, `jacobi_am`,
`jacobi_any_m`, `jacobi_complex`, `jacobi_inverse`, `klein_j`, `nome`, `parameter_from_nome`, `reduce_tau`, `theta`,
`theta_prime`, `theta_tau`, `third_kind`, `weierstrass` and `weierstrass_zeta` cite the DLMF. None of these
citations is checked at the source yet: the formula and the code were not compared with an equation of the DLMF,
and no equation number is written. Each stays `read: none`. A later run that can read the pages sets
`read: direct` and the locator `Eq. <number>, https://dlmf.nist.gov/<section>#E<n>` per spec.
