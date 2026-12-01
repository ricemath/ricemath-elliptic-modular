//! The Jacobi elliptic functions `sn`, `cn`, `dn` of a complex argument `z = x + i y` and a
//! real parameter `m` in `[0, 1]`.
//!
//! Status: planned. Row `JACOBI-COMPLEX` writes this module and its test file
//! `tests/jacobi_complex.rs`, and sets `status: implemented` in the spec file named below.
//! It needs the functions of the module `jacobi` (row `JACOBI-REAL`). Nothing else is in this
//! file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn jacobi_sn_cn_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<(Complex<T>, Complex<T>, Complex<T>), Error>
//! pub fn jacobi_sn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! pub fn jacobi_cn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! pub fn jacobi_dn_complex<T: Float>(z: Complex<T>, m: T) -> Result<Complex<T>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/jacobi_complex.yaml` | the four functions | `values.tsv jacobi_sn_complex` (also `jacobi_cn_complex`, `jacobi_dn_complex`) |
//!
//! Method (design point C7 of `PLAN.md`: the addition formulas with the real functions at
//! `x` with parameter `m` and at `y` with the complementary parameter `1 - m`; keep it, the
//! tolerance factors were measured for it with a float mirror in `tools/oracle/mirror.py`).
//!
//! Inputs, checked first: `m` finite and in `[0, 1]` (`Error::InvalidInput` `"m"`, checked
//! before `z`), both parts of `z` finite (`Error::InvalidInput` `"z"`).
//!
//! ```text
//! (s, c, d)    = crate::jacobi::jacobi_sn_cn_dn(x, m)
//! (s1, c1, d1) = crate::jacobi::jacobi_sn_cn_dn(y, 1 - m)
//! den = c1 * c1 + m * (s * s) * (s1 * s1)
//! den == 0: Error::NoValue (a pole)
//! sn = (s * d1 / den,  c * d * s1 * c1 / den)
//! cn = (c * c1 / den,  -(s * d * s1 * d1) / den)
//! dn = (d * c1 * d1 / den, -(m * s * c * s1) / den)
//! ```
//!
//! Each part is divided by `den` on its own (not a complex division). Each result goes
//! through `crate::error::value_c` (`Error::NoValue` when a part is not finite). Near a pole
//! the values are large and the fixture bound has the term `|z| |d f / d z|`.
