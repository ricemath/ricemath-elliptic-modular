//! The Eisenstein series `E4` and `E6`, the modular discriminant `Delta` and the Klein
//! j-invariant, for `tau` in the upper half plane.
//!
//! Status: planned. Row `EISENSTEIN-DISCRIMINANT-AND-J` writes this module and its test file
//! `tests/modular.rs`, and sets `status: implemented` in the spec files named below. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn eisenstein_e4<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn eisenstein_e6<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn modular_discriminant<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! pub fn klein_j<T: Float>(tau: Complex<T>) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/eisenstein.yaml` | `eisenstein_e4`, `eisenstein_e6` | `values.tsv eisenstein_e4` (also `eisenstein_e6`) |
//! | `spec/klein_j.yaml` | `modular_discriminant`, `klein_j` | `values.tsv klein_j` (also `modular_discriminant`) |
//!
//! Normalization: `E4 = 1 + 240 sum sigma_3(n) q^n`, `E6 = 1 - 504 sum sigma_5(n) q^n`,
//! `Delta = q prod (1 - q^n)^24 = eta^24`, `j = E4^3 / Delta` (so `j(i) = 1728`, `j(rho) = 0`),
//! with `q = exp(2 pi i tau)` and `sigma_k(n)` the sum of the k-th powers of the divisors of
//! `n`.
//!
//! Method (design point C8 of `PLAN.md`; keep it, the tolerance factors of the fixture rows
//! were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! 1. `let r = crate::modular_group::reduce_tau(tau)?;` (its errors pass through: the input
//!    rules are the ones of `reduce_tau`). `tp = r.tau`, `s = r.automorphy_factor(tau)`.
//! 2. `q = Complex::new(-(2 * PI * tp.im), 2 * PI * tp.re).exp()` (here `|q| < 0.0044`).
//! 3. The series of `E4` (`k = 4`, `c = 240`) and `E6` (`k = 6`, `c = -504`) at `tp`:
//!    `sum = 1`, `qn = 1`, `an = 1`; for `n = 1, 2, ...`: `qn = qn * q`, `an = an * |q|`,
//!    `sum = sum + qn.scale(c * sigma_{k-1}(n))` (`sigma` summed in `u64` over the divisors,
//!    then converted: exact); stop after the term `n` when
//!    `an * n^k * 1024 <= EPSILON`; after 64 terms `Error::NoConvergence`.
//! 4. The product at `tp`: `p = 1`, `qn = 1`; for `n = 1, 2, ...`: `qn = qn * q`,
//!    `p = p * (1 - qn)`; stop after the factor `n` when `|qn| <= EPSILON / 64`; after 64
//!    factors `Error::NoConvergence`. `p24 = p16 * p8` by squaring (`p2 = p * p`, `p4`,
//!    `p8`, `p16`), `delta_tp = q * p24`.
//! 5. With `s2 = s * s`, `s4 = s2 * s2`:
//!    `eisenstein_e4 = E4(tp) / s4`, `eisenstein_e6 = E6(tp) / (s2 * s2 * s2)`,
//!    `modular_discriminant = delta_tp / (s4 * s4 * s4)`,
//!    `klein_j = E4(tp) * E4(tp) * E4(tp) / delta_tp` (j is invariant: no factor).
//!    Each result through `crate::error::value_c`.
//!
//! `Delta` comes from the product, not from `(E4^3 - E6^2) / 1728`, which cancels by the
//! factor `1 / |q|` (more than 200).
