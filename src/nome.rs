//! The nome `q(m) = exp(-pi K(1 - m) / K(m))` and its inverse, the parameter `m(q)`.
//!
//! Status: planned. Row `NOME-AND-INVERSE` writes this module and its test file
//! `tests/nome.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn nome<T: Float>(m: T) -> Result<T, Error>
//! pub fn parameter_from_nome<T: Float>(q: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/nome.yaml` | `nome` | `values.tsv nome` |
//! | `spec/parameter_from_nome.yaml` | `parameter_from_nome` | `values.tsv parameter_from_nome` |
//!
//! Method (design point C6 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! `nome(m)`: input `m` finite and in `[0, 1]`, else `Error::InvalidInput` with the name
//! `"m"` (use `crate::error::check_range`). `m == 0` gives 0, `m == 1` gives 1 (exact).
//!
//! ```text
//! m <= 1/2:  kp = sqrt(1 - m); r = sqrt(kp)
//!            lam = m / (2 (1 + kp) (1 + r)^2)        (= (1 - r) / (2 (1 + r)), no cancellation)
//!            l4 = (lam^2)^2
//!            q = lam (1 + l4 (2 + l4 (15 + l4 (150 + l4 1707))))
//! m > 1/2:   q = exp(-pi g1 / g2), g1 = agm(1, sqrt(1 - m)), g2 = agm(1, sqrt(m))
//! ```
//!
//! `agm` is `crate::complete::agm` (crate-internal; it returns `Result`). The series form for
//! `m <= 1/2` keeps the relative accuracy of `q ~ m / 16` for a small `m`, where the form
//! with `exp` loses `ln(16 / m)` rounding errors.
//!
//! `parameter_from_nome(q)`: input `q` finite and in `[0, 1]`, else `Error::InvalidInput`
//! with the name `"q"`. `q == 0` gives 0. `q >= 0.9` gives 1 exactly (there `1 - m` is below
//! `1e-39`, so the nearest value of both types is 1). Else, with the sums
//! `s2 = sum over n >= 0 of q^(n (n + 1))` and `s3 = 1 + 2 sum over n >= 1 of q^(n^2)`:
//!
//! ```text
//! p = q; t2 = 1; t3 = 1; s2 = 1; s3 = 1
//! loop (at most 60 times, then Error::NoConvergence):
//!     t3 = t3 * p          (= q^(n^2))
//!     t2 = t2 * p * q      (= q^(n (n + 1)))
//!     s2 = s2 + t2; s3 = s3 + 2 t3
//!     if t3 < EPSILON / 8: stop
//!     p = p * q^2          (q^2 computed once, before the loop)
//! r = s2 / s3; m = 16 q (r^2)^2
//! ```
//!
//! This is `m = (theta2(0, q) / theta3(0, q))^4` with the factor `q^(1/4)` of `theta2` taken
//! out, so no root of `q` is rounded.
