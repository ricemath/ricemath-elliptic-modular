//! Elliptic and modular functions for `f32` and `f64`: the complete elliptic integrals
//! `K(m)` and `E(m)`, the nome `q(m)` and its inverse, the Jacobi elliptic functions `sn`,
//! `cn`, `dn` and the amplitude `am` of a real and of a complex argument, the Jacobi theta
//! functions of a complex argument and a complex nome, and the modular functions of `tau` in
//! the upper half plane: the Dedekind eta function, the Eisenstein series `E4` and `E6`, the
//! modular discriminant and the Klein j-invariant, with the reduction of `tau` to the
//! fundamental domain of the modular group.
//!
//! The functions are generic over the sealed trait [`Float`]; a complex value is a
//! [`Complex`]. Every function returns a value or an [`Error`]. The parameter of the elliptic
//! functions is `m = k^2`; the nome is `q = exp(i pi tau)` for the theta functions and
//! `exp(2 pi i tau)` in the q-series of the modular functions (`PLAN.md`, design point C4).
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`complete`] and [`modular_group`] are written. Each other function
//! module holds the description of the functions that a row writes; functions are called by
//! their module path, for example `ricemath_elliptic_modular::complete::ellipk`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_elliptic_modular::{ellipe, ellipk};
//! // The Legendre relation at m = 1/2: 2 E K - K^2 = pi / 2.
//! let (k, e) = (ellipk(0.5_f64).unwrap(), ellipe(0.5_f64).unwrap());
//! assert!((2.0 * e * k - k * k - core::f64::consts::FRAC_PI_2).abs() < 1e-15);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;

pub mod complete;
pub mod eta;
pub mod jacobi;
pub mod jacobi_complex;
pub mod modular;
pub mod modular_group;
pub mod nome;
pub mod theta;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use complete::{ellipe, ellipk};
pub use modular_group::{Reduced, reduce_tau};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
