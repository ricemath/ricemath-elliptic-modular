//! Elliptic and modular functions for `f32` and `f64`: the complete elliptic integrals
//! `K(m)` and `E(m)`, the nome `q(m)` and its inverse, the Jacobi elliptic functions `sn`,
//! `cn`, `dn` and the amplitude `am` of a real and of a complex argument, the Jacobi theta
//! functions of a complex argument and a complex nome, and the modular functions of `tau` in
//! the upper half plane: the Dedekind eta function, the Eisenstein series `E4` and `E6`, the
//! modular discriminant and the Klein j-invariant, with the reduction of `tau` to the
//! fundamental domain of the modular group.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The functions are generic over the sealed trait [`Float`]; a complex value is a
//! [`Complex`]. Every function returns a value or an [`Error`]. The parameter of the elliptic
//! functions is `m = k^2`; the nome is `q = exp(i pi tau)` for the theta functions and
//! `exp(2 pi i tau)` in the q-series of the modular functions (`PLAN.md`, design point C4).
//!
//! Every public function is available at the crate root, for example
//! `ricemath_elliptic_modular::ellipk`, and in its module, for example
//! `ricemath_elliptic_modular::complete::ellipk`.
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
//!
//! ```
//! use ricemath_elliptic_modular::{
//!     Complex, THETA_Q_MAX, dedekind_eta, eisenstein_e4, jacobi_am, jacobi_sn_cn_dn,
//!     jacobi_sn_complex, klein_j, modular_discriminant, nome, parameter_from_nome, theta3,
//! };
//! assert!(nome(0.5_f64).is_ok() && parameter_from_nome(0.01_f64).is_ok());
//! assert!(jacobi_sn_cn_dn(0.3_f64, 0.5).is_ok() && jacobi_am(0.3_f64, 0.5).is_ok());
//! let z = Complex::new(0.1_f64, 0.1);
//! let tau = Complex::new(0.1_f64, 1.2);
//! assert!(jacobi_sn_complex(z, 0.5).is_ok());
//! assert!(theta3(z, Complex::new(0.1, 0.0)).is_ok());
//! assert!(eisenstein_e4(tau).is_ok() && klein_j(tau).is_ok());
//! assert!(modular_discriminant(tau).is_ok() && dedekind_eta(tau).is_ok());
//! assert!(THETA_Q_MAX > 0.0);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod complex;
mod error;
mod float;
mod number;
mod numeric_slope;

pub mod complete;
pub mod curve;
pub mod eta;
pub mod jacobi;
pub mod jacobi_complex;
pub mod modular;
pub mod modular_group;
pub mod nome;
pub mod theta;
pub mod uncertain;

pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the functions.
pub use complete::{ellipe, ellipe_ratio, ellipk, ellipk_ratio};
pub use eta::dedekind_eta;
pub use jacobi::{
    jacobi_am, jacobi_am_ratio, jacobi_cn, jacobi_cn_ratio, jacobi_dn, jacobi_dn_ratio, jacobi_sn,
    jacobi_sn_cn_dn, jacobi_sn_cn_dn_ratio, jacobi_sn_ratio,
};
pub use jacobi_complex::{
    jacobi_cn_complex, jacobi_cn_complex_ratio, jacobi_cn_complex_u, jacobi_dn_complex,
    jacobi_dn_complex_ratio, jacobi_dn_complex_u, jacobi_sn_cn_dn_complex,
    jacobi_sn_cn_dn_complex_ratio, jacobi_sn_cn_dn_complex_u, jacobi_sn_complex,
    jacobi_sn_complex_ratio, jacobi_sn_complex_u,
};
pub use modular::{eisenstein_e4, eisenstein_e6, klein_j, modular_discriminant};
pub use modular_group::{Reduced, reduce_tau};
pub use nome::{nome, nome_ratio, parameter_from_nome, parameter_from_nome_ratio};
pub use theta::{THETA_Q_MAX, theta1, theta2, theta3, theta4};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
