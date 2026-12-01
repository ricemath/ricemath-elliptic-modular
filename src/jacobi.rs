//! The Jacobi elliptic functions `sn`, `cn`, `dn` and the amplitude `am` of a real argument
//! `u` and a parameter `m` in `[0, 1]`.
//!
//! Status: planned. Row `JACOBI-REAL` writes this module and its test file
//! `tests/jacobi.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn jacobi_sn_cn_dn<T: Float>(u: T, m: T) -> Result<(T, T, T), Error>
//! pub fn jacobi_sn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_cn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_dn<T: Float>(u: T, m: T) -> Result<T, Error>
//! pub fn jacobi_am<T: Float>(u: T, m: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/jacobi.yaml` | `jacobi_sn_cn_dn`, `jacobi_sn`, `jacobi_cn`, `jacobi_dn` | `values.tsv jacobi_sn` (also `jacobi_cn`, `jacobi_dn`) |
//! | `spec/jacobi_am.yaml` | `jacobi_am` | `values.tsv jacobi_am` |
//!
//! Method (design point C7 of `PLAN.md`: the descending Landen transformation, also called
//! the AGM method; keep it, the tolerance factors of the fixture rows were measured for it
//! with a float mirror in `tools/oracle/mirror.py`). One private function computes the
//! amplitude `phi` and `(sn, cn, dn)`; the five public functions call it.
//!
//! Inputs, checked first: `m` finite and in `[0, 1]` (`Error::InvalidInput` `"m"`, checked
//! before `u`), `u` finite (`Error::InvalidInput` `"u"`).
//!
//! `m == 1`: `sn = tanh(u)`, `cn = dn = 1 / cosh(u)`, `am = atan(sinh(u))`.
//!
//! Else, with fixed arrays of 30 values on the stack (no allocation):
//!
//! ```text
//! m1 = 1 - m                               (exact for m in [1/2, 1])
//! a[0] = 1; c[0] = sqrt(m); b = sqrt(m1); n = 0
//! while |c[n]| > EPSILON * a[n]:
//!     n = n + 1; when n == 30: Error::NoConvergence
//!     a[n] = (a[n-1] + b) / 2
//!     c[n] = c[n-1]^2 / (4 a[n])           (not (a - b) / 2: no cancellation)
//!     b = sqrt(a[n-1] * b)
//! phi = scalbn(u * a[n], n)                (= 2^n a[n] u, exact scaling)
//! for j = n down to 1:
//!     phi = (phi + asin(c[j] / a[j] * sin(phi))) / 2
//! am = phi; sn = sin(phi); cn = cos(phi)
//! dn = sqrt(m1 + m * cn * cn)              (not sqrt(1 - m sn^2): no cancellation near m = 1)
//! ```
//!
//! `m == 0` needs no special case (no step: `sn = sin u`, `cn = cos u`, `dn = 1`, `am = u`).
//! The results are bounded, so no result check is needed. Accuracy: for a large `|u|` the
//! phase `phi` holds the rounding error of `u` times `2^n a[n]`; the fixture bound has the
//! term `|u| |d f / d u|` for that (the header of `values.tsv`). Near `m = 1` and `u` near
//! an odd multiple of `K(m)` the value of `cn` is small and the absolute rounding of
//! `cos(phi)` dominates: the fixture rows of that `m` have a larger factor `k` (measured).
