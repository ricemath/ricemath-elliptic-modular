//! The Dedekind eta function `eta(tau) = q^(1/24) prod (1 - q^n)`, `q = exp(2 pi i tau)`, for
//! `tau` in the upper half plane.
//!
//! Status: planned. Row `DEDEKIND-ETA` writes this module and its test file `tests/eta.rs`,
//! and sets `status: implemented` in the spec file named below. Nothing else is in this file
//! yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn dedekind_eta<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/dedekind_eta.yaml` | `dedekind_eta` | `values.tsv dedekind_eta` |
//!
//! Method (design point C8 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! 1. `let r = crate::modular_group::reduce_tau(tau)?;` (its errors pass through).
//!    `tp = r.tau`, `s = r.automorphy_factor(tau)`.
//! 2. `q = Complex::new(-(2 * PI * tp.im), 2 * PI * tp.re).exp()`.
//! 3. The product at `tp`: `p = 1`, `qn = 1`; for `n = 1, 2, ...`: `qn = qn * q`,
//!    `p = p * (1 - qn)`; stop after the factor `n` when `|qn| <= EPSILON / 64`; after 64
//!    factors `Error::NoConvergence`.
//! 4. `pre = Complex::new(-(PI * tp.im / 12), PI * tp.re / 12).exp()` (`= q^(1/24)`),
//!    `root = Complex::new(0, PI * r.eta_root / 12).exp()`.
//! 5. `eta = pre * p / (root * s.sqrt())` (principal square root), through
//!    `crate::error::value_c`.
//!
//! The transformation `eta(tau') = root * sqrt(c tau + d) * eta(tau)` with
//! `root = exp(i pi r / 12)` is the one that `reduce_tau` documents for `eta_root`.
