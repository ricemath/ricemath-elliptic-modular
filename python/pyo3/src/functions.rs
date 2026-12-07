//! The public functions of the ctypes layer, with the same names, parameters and f64 / f32 forms.
//!
//! Each row is the row of `capi/src/lib.rs` for the same C export. The math runs with the GIL
//! released (`Python::detach`); no function takes a Python callback. A panic becomes the
//! `PanicError` of the C status 6, as the C boundary does.

use core::panic::AssertUnwindSafe;
use pyo3::prelude::*;
use pyo3::types::PyComplex;
use ricemath_elliptic_modular::{
    Complex, Error, Float, Reduced, complete, eta, jacobi, jacobi_complex, modular, modular_group,
    theta,
};

/// The C status of a caught panic.
const PANIC: i32 = 6;

/// A float type of the package, with the conversions to and from a Python float.
trait Real: Float + Send {
    /// The value of a Python float, rounded to nearest as the C call converts it.
    fn from_f64(x: f64) -> Self;
    /// The value as a Python float.
    fn to_f64(self) -> f64;
}

impl Real for f64 {
    fn from_f64(x: f64) -> Self {
        x
    }
    fn to_f64(self) -> f64 {
        self
    }
}

impl Real for f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "ctypes c_float rounds a Python float to nearest in the same way"
    )]
    fn from_f64(x: f64) -> Self {
        x as f32
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
}

/// A complex argument: the value of `complex(v)`, as the ctypes layer converts it.
fn complex_arg<T: Real>(v: &Bound<'_, PyAny>) -> PyResult<Complex<T>> {
    let value = v.py().get_type::<PyComplex>().call1((v,))?;
    let value = value.cast_into::<PyComplex>()?;
    Ok(Complex {
        re: T::from_f64(value.real()),
        im: T::from_f64(value.imag()),
    })
}

/// A Python complex of a Rust complex.
fn py_complex<T: Real>(py: Python<'_>, z: Complex<T>) -> Bound<'_, PyAny> {
    PyComplex::from_doubles(py, z.re.to_f64(), z.im.to_f64()).into_any()
}

/// A record class of `pyrmellipticmodular._records`, called with `args`.
fn record<'py>(
    py: Python<'py>,
    class: &str,
    args: impl IntoPyObject<'py, Target = pyo3::types::PyTuple>,
) -> PyResult<Bound<'py, PyAny>> {
    py.import("pyrmellipticmodular._records")?
        .getattr(class)?
        .call1(args)
}

/// Run the math with the GIL released and map a Rust error or a panic to the C status class.
fn run<T: Send, F>(py: Python<'_>, params: &[&str], f: F) -> PyResult<T>
where
    F: FnOnce() -> Result<T, Error> + Send,
{
    match py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(f))) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => Err(super::rust_error(py, &e, params)),
        Err(_) => Err(super::status_error(
            py,
            PANIC,
            "",
            "the library had an internal error",
        )),
    }
}

/// The output of a value kind, as the ctypes layer returns it.
trait Output<'py> {
    /// The Python object of the value.
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>>;
}

impl<'py> Output<'py> for f64 {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(self.into_pyobject(py)?.into_any())
    }
}

impl<'py> Output<'py> for f32 {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        f64::from(self).output(py)
    }
}

impl<'py, T: Real> Output<'py> for Complex<T> {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(py_complex(py, self))
    }
}

impl<'py, T: Real> Output<'py> for (T, T, T) {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let (sn, cn, dn) = self;
        record(py, "SnCnDn", (sn.to_f64(), cn.to_f64(), dn.to_f64()))
    }
}

impl<'py, T: Real> Output<'py> for (Complex<T>, Complex<T>, Complex<T>) {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let (sn, cn, dn) = self;
        let args = (py_complex(py, sn), py_complex(py, cn), py_complex(py, dn));
        record(py, "SnCnDnComplex", args)
    }
}

impl<'py, T: Real> Output<'py> for [Complex<T>; 4] {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let [a, b, c, d] = self;
        let args = (
            py_complex(py, a),
            py_complex(py, b),
            py_complex(py, c),
            py_complex(py, d),
        );
        record(py, "Theta", args)
    }
}

impl<'py, T: Real> Output<'py> for Reduced<T> {
    fn output(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let tau = py_complex(py, self.tau);
        let args = (tau, self.a, self.b, self.c, self.d, self.eta_root);
        record(py, "Reduced", args)
    }
}

/// The Python type of a parameter kind.
macro_rules! ptype {
    (real, $py:lifetime) => { f64 };
    (complex, $py:lifetime) => { &Bound<$py, PyAny> };
}

/// The Rust value of a parameter.
macro_rules! arg {
    (real, $t:ty, $x:ident) => {
        <$t as Real>::from_f64($x)
    };
    (complex, $t:ty, $x:ident) => {
        complex_arg::<$t>($x)?
    };
}

/// The f64 and f32 functions of one C row.
macro_rules! row {
    ($doc:literal, $name:ident, $f32:ident, $path:path, ($($arg:ident: $kind:ident),+)) => {
        row!(@one $doc, $name, $path, ($($arg: $kind),+), f64);
        row!(@one $doc, $f32, $path, ($($arg: $kind),+), f32);
    };
    (@one $doc:literal, $name:ident, $path:path, ($($arg:ident: $kind:ident),+), $t:ty) => {
        #[doc = $doc]
        #[pyfunction]
        fn $name<'py>(py: Python<'py>, $($arg: ptype!($kind, 'py)),+) -> PyResult<Bound<'py, PyAny>> {
            $(let $arg = arg!($kind, $t, $arg);)+
            run(py, &[$(stringify!($arg),)+ "out"], move || $path($($arg),+))?.output(py)
        }
    };
}

/// Every function name, in the order of the rows below, for registration.
macro_rules! register {
    ($m:ident, $($name:ident),+ $(,)?) => {
        $($m.add_function(wrap_pyfunction!($name, $m)?)?;)+
    };
}

// Module `complete`: complete and incomplete elliptic integrals and Carlson forms.
row! { "The complete elliptic integral of the first kind `K(m)`.", ellipk, ellipk_f32, complete::ellipk, (m: real) }
row! { "The complete elliptic integral of the second kind `E(m)`.", ellipe, ellipe_f32, complete::ellipe, (m: real) }
row! { "Carlson symmetric first-kind integral `RF(x, y, z)`.", carlson_rf, carlson_rf_f32, complete::carlson_rf, (x: real, y: real, z: real) }
row! { "Carlson symmetric second-kind integral `RD(x, y, z)`.", carlson_rd, carlson_rd_f32, complete::carlson_rd, (x: real, y: real, z: real) }
row! { "Carlson degenerate integral `RC(x, y)`.", carlson_rc, carlson_rc_f32, complete::carlson_rc, (x: real, y: real) }
row! { "The incomplete elliptic integral of the first kind `F(phi | m)`.", ellipf, ellipf_f32, complete::ellipf, (phi: real, m: real) }
row! { "The incomplete elliptic integral of the second kind `E(phi | m)`.", ellipe_incomplete, ellipe_incomplete_f32, complete::ellipe_incomplete, (phi: real, m: real) }
row! { "Carlson symmetric third-kind integral `RJ(x, y, z, p)`.", carlson_rj, carlson_rj_f32, complete::carlson_rj, (x: real, y: real, z: real, p: real) }
row! { "Carlson symmetric integral `RG(x, y, z)`.", carlson_rg, carlson_rg_f32, complete::carlson_rg, (x: real, y: real, z: real) }
row! { "The complete elliptic integral of the third kind `Pi(n | m)`.", ellippi, ellippi_f32, complete::ellippi, (n: real, m: real) }
row! { "The incomplete elliptic integral of the third kind `Pi(n; phi | m)`.", ellippi_incomplete, ellippi_incomplete_f32, complete::ellippi_incomplete, (n: real, phi: real, m: real) }

// Module `jacobi`: real Jacobi functions.
row! { "The Jacobi elliptic functions `sn`, `cn` and `dn` of `(u | m)`.", jacobi_sn_cn_dn, jacobi_sn_cn_dn_f32, jacobi::jacobi_sn_cn_dn, (u: real, m: real) }
row! { "The Jacobi elliptic function `sn(u | m)`.", jacobi_sn, jacobi_sn_f32, jacobi::jacobi_sn, (u: real, m: real) }
row! { "The Jacobi elliptic function `cn(u | m)`.", jacobi_cn, jacobi_cn_f32, jacobi::jacobi_cn, (u: real, m: real) }
row! { "The Jacobi elliptic function `dn(u | m)`.", jacobi_dn, jacobi_dn_f32, jacobi::jacobi_dn, (u: real, m: real) }
row! { "Jacobi sn, cn, dn for every finite parameter m.", jacobi_sn_cn_dn_any_m, jacobi_sn_cn_dn_any_m_f32, jacobi::jacobi_sn_cn_dn_any_m, (u: real, m: real) }
row! { "Jacobi sn for every finite parameter m.", jacobi_sn_any_m, jacobi_sn_any_m_f32, jacobi::jacobi_sn_any_m, (u: real, m: real) }
row! { "Jacobi cn for every finite parameter m.", jacobi_cn_any_m, jacobi_cn_any_m_f32, jacobi::jacobi_cn_any_m, (u: real, m: real) }
row! { "Jacobi dn for every finite parameter m.", jacobi_dn_any_m, jacobi_dn_any_m_f32, jacobi::jacobi_dn_any_m, (u: real, m: real) }
row! { "The Jacobi amplitude `am(u | m)`.", jacobi_am, jacobi_am_f32, jacobi::jacobi_am, (u: real, m: real) }
row! { "Principal inverse Jacobi sn, in [-K, K].", jacobi_arcsn, jacobi_arcsn_f32, jacobi::jacobi_arcsn, (x: real, m: real) }
row! { "Principal inverse Jacobi cn, in [0, 2K].", jacobi_arccn, jacobi_arccn_f32, jacobi::jacobi_arccn, (x: real, m: real) }
row! { "Principal inverse Jacobi dn, in [0, K].", jacobi_arcdn, jacobi_arcdn_f32, jacobi::jacobi_arcdn, (x: real, m: real) }
row! { "Jacobi epsilon E(am(u | m) | m).", jacobi_epsilon, jacobi_epsilon_f32, jacobi::jacobi_epsilon, (u: real, m: real) }
row! { "Jacobi zeta: epsilon minus u E(m)/K(m).", jacobi_zeta, jacobi_zeta_f32, jacobi::jacobi_zeta, (u: real, m: real) }

// Module `jacobi_complex`: complex Jacobi functions.
row! { "Complex Jacobi `(sn, cn, dn)(z | m)`.", jacobi_sn_cn_dn_complex, jacobi_sn_cn_dn_complex_f32, jacobi_complex::jacobi_sn_cn_dn_complex, (z: complex, m: real) }
row! { "Complex Jacobi `sn(z | m)`.", jacobi_sn_complex, jacobi_sn_complex_f32, jacobi_complex::jacobi_sn_complex, (z: complex, m: real) }
row! { "Complex Jacobi `cn(z | m)`.", jacobi_cn_complex, jacobi_cn_complex_f32, jacobi_complex::jacobi_cn_complex, (z: complex, m: real) }
row! { "Complex Jacobi `dn(z | m)`.", jacobi_dn_complex, jacobi_dn_complex_f32, jacobi_complex::jacobi_dn_complex, (z: complex, m: real) }

// Module `modular_group`: reduction to the fundamental domain.
row! { "Reduce the period ratio tau to the modular fundamental domain.", reduce_tau, reduce_tau_f32, modular_group::reduce_tau, (tau: complex) }

// Module `eta`: Dedekind eta and Eisenstein E2.
row! { "Dedekind eta, using `q = exp(2 pi i tau)`.", dedekind_eta, dedekind_eta_f32, eta::dedekind_eta, (tau: complex) }
row! { "Quasi-modular Eisenstein E2.", eisenstein_e2, eisenstein_e2_f32, eta::eisenstein_e2, (tau: complex) }

// Module `nome`: the nome and its inverse.
row! { "The elliptic nome `q(m)`.", nome, nome_f32, ricemath_elliptic_modular::nome, (m: real) }
row! { "The parameter `m(q)` of an elliptic nome.", parameter_from_nome, parameter_from_nome_f32, ricemath_elliptic_modular::nome::parameter_from_nome, (q: real) }

// Module `theta`: Jacobi theta functions.
row! { "Jacobi theta1 with nome `q`.", theta1, theta1_f32, theta::theta1, (z: complex, q: complex) }
row! { "Jacobi theta2 with nome `q`.", theta2, theta2_f32, theta::theta2, (z: complex, q: complex) }
row! { "Jacobi theta3 with nome `q`.", theta3, theta3_f32, theta::theta3, (z: complex, q: complex) }
row! { "Jacobi theta4 with nome `q`.", theta4, theta4_f32, theta::theta4, (z: complex, q: complex) }
row! { "The z derivative of theta1.", theta1_prime, theta1_prime_f32, theta::theta1_prime, (z: complex, q: complex) }
row! { "The z derivative of theta2.", theta2_prime, theta2_prime_f32, theta::theta2_prime, (z: complex, q: complex) }
row! { "The z derivative of theta3.", theta3_prime, theta3_prime_f32, theta::theta3_prime, (z: complex, q: complex) }
row! { "The z derivative of theta4.", theta4_prime, theta4_prime_f32, theta::theta4_prime, (z: complex, q: complex) }
row! { "Four theta values with continuous tau phase.", theta_tau, theta_tau_f32, theta::theta_tau, (z: complex, tau: complex) }

// Module `modular`: modular forms and Weierstrass functions.
row! { "Eisenstein E4.", eisenstein_e4, eisenstein_e4_f32, modular::eisenstein_e4, (tau: complex) }
row! { "Eisenstein E6.", eisenstein_e6, eisenstein_e6_f32, modular::eisenstein_e6, (tau: complex) }
row! { "Modular discriminant.", modular_discriminant, modular_discriminant_f32, modular::modular_discriminant, (tau: complex) }
row! { "Klein j.", klein_j, klein_j_f32, modular::klein_j, (tau: complex) }
row! { "Weierstrass g2 for periods 1 and tau.", weierstrass_g2, weierstrass_g2_f32, modular::weierstrass_g2, (tau: complex) }
row! { "Weierstrass g3 for periods 1 and tau.", weierstrass_g3, weierstrass_g3_f32, modular::weierstrass_g3, (tau: complex) }
row! { "Weierstrass p for periods 1 and tau.", weierstrass_p, weierstrass_p_f32, modular::weierstrass_p, (z: complex, tau: complex) }
row! { "Weierstrass p prime for periods 1 and tau.", weierstrass_p_prime, weierstrass_p_prime_f32, modular::weierstrass_p_prime, (z: complex, tau: complex) }
row! { "Weierstrass zeta for periods 1 and tau.", weierstrass_zeta, weierstrass_zeta_f32, modular::weierstrass_zeta, (z: complex, tau: complex) }
row! { "Weierstrass sigma for periods 1 and tau.", weierstrass_sigma, weierstrass_sigma_f32, modular::weierstrass_sigma, (z: complex, tau: complex) }

/// Add every function to the module.
pub(crate) fn add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    register!(
        m,
        ellipk,
        ellipk_f32,
        ellipe,
        ellipe_f32,
        carlson_rf,
        carlson_rf_f32,
        carlson_rd,
        carlson_rd_f32,
        carlson_rc,
        carlson_rc_f32,
        ellipf,
        ellipf_f32,
        ellipe_incomplete,
        ellipe_incomplete_f32,
        carlson_rj,
        carlson_rj_f32,
        carlson_rg,
        carlson_rg_f32,
        ellippi,
        ellippi_f32,
        ellippi_incomplete,
        ellippi_incomplete_f32,
        jacobi_sn_cn_dn,
        jacobi_sn_cn_dn_f32,
        jacobi_sn,
        jacobi_sn_f32,
        jacobi_cn,
        jacobi_cn_f32,
        jacobi_dn,
        jacobi_dn_f32,
        jacobi_sn_cn_dn_any_m,
        jacobi_sn_cn_dn_any_m_f32,
        jacobi_sn_any_m,
        jacobi_sn_any_m_f32,
        jacobi_cn_any_m,
        jacobi_cn_any_m_f32,
        jacobi_dn_any_m,
        jacobi_dn_any_m_f32,
        jacobi_am,
        jacobi_am_f32,
        jacobi_arcsn,
        jacobi_arcsn_f32,
        jacobi_arccn,
        jacobi_arccn_f32,
        jacobi_arcdn,
        jacobi_arcdn_f32,
        jacobi_epsilon,
        jacobi_epsilon_f32,
        jacobi_zeta,
        jacobi_zeta_f32,
        jacobi_sn_cn_dn_complex,
        jacobi_sn_cn_dn_complex_f32,
        jacobi_sn_complex,
        jacobi_sn_complex_f32,
        jacobi_cn_complex,
        jacobi_cn_complex_f32,
        jacobi_dn_complex,
        jacobi_dn_complex_f32,
        reduce_tau,
        reduce_tau_f32,
        dedekind_eta,
        dedekind_eta_f32,
        eisenstein_e2,
        eisenstein_e2_f32,
        nome,
        nome_f32,
        parameter_from_nome,
        parameter_from_nome_f32,
        theta1,
        theta1_f32,
        theta2,
        theta2_f32,
        theta3,
        theta3_f32,
        theta4,
        theta4_f32,
        theta1_prime,
        theta1_prime_f32,
        theta2_prime,
        theta2_prime_f32,
        theta3_prime,
        theta3_prime_f32,
        theta4_prime,
        theta4_prime_f32,
        theta_tau,
        theta_tau_f32,
        eisenstein_e4,
        eisenstein_e4_f32,
        eisenstein_e6,
        eisenstein_e6_f32,
        modular_discriminant,
        modular_discriminant_f32,
        klein_j,
        klein_j_f32,
        weierstrass_g2,
        weierstrass_g2_f32,
        weierstrass_g3,
        weierstrass_g3_f32,
        weierstrass_p,
        weierstrass_p_f32,
        weierstrass_p_prime,
        weierstrass_p_prime_f32,
        weierstrass_zeta,
        weierstrass_zeta_f32,
        weierstrass_sigma,
        weierstrass_sigma_f32,
    );
    Ok(())
}
