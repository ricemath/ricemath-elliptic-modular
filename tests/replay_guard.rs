//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no function of the crate), so
//! they prove that the bounds of the fixtures hold for exact data, for every function of the
//! plan.

pub mod common;

use std::collections::HashMap;

use common::{Table, error_of, opt};
use ricemath_elliptic_modular::complete::{ellipe, ellipk};
use ricemath_elliptic_modular::modular_group::reduce_tau;
use ricemath_elliptic_modular::{Complex, Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay_real::<f64, _>("ellipk", |m, _| ellipk(m).map(|v| v * (1.0 + 1e-13)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    let (oracle, bound) = f32_ellipe_zero_bound();
    let broken = f32_guard_value(oracle, bound);
    common::replay_real::<f32, _>("ellipe", |m, _| {
        ellipe(m).map(|v| if m == 0.0 { broken } else { v })
    });
}

/// Use an existing exact-input row; no oracle value is duplicated in the test.
fn f32_ellipe_zero_bound() -> (f32, f64) {
    let table = Table::read::<f32>("values");
    let row = table
        .rows
        .iter()
        .find(|r| r[table.col("function")] == "ellipe" && common::num(&r[table.col("a")]) == 0.0)
        .expect("ellipe fixture at m = 0");
    let oracle = f32::from_f64(common::num(&row[table.col("o")]));
    let bound = common::num(&row[table.col("k")])
        * f64::from(f32::EPSILON)
        * common::num(&row[table.col("scale")]);
    (oracle, bound)
}

fn f32_guard_value(oracle: f32, bound: f64) -> f32 {
    // Leave room for f32 rounding while exceeding the row's current bound.
    f32::from_f64(f64::from(oracle) + 2.0 * bound)
}

#[test]
fn f32_ellipe_zero_keeps_a_local_tolerance() {
    let (oracle, bound) = f32_ellipe_zero_bound();
    // The constant endpoint must not inherit cancellation errors from negative m.
    assert!(bound <= 16.0 * f64::from(f32::EPSILON) * f64::from(oracle));
}

#[test]
fn f32_guard_stays_outside_wider_fixture_bounds() {
    let (oracle, bound) = f32_ellipe_zero_bound();
    // Denser grids can raise the shared tolerance for every ellipe row.
    for factor in [1.0, 2.0, 8.0, 64.0] {
        let bound = factor * bound;
        let broken = f32_guard_value(oracle, bound);
        let error = f64::from(broken) - f64::from(oracle);
        assert!(error > bound, "error {error:e} must exceed bound {bound:e}");
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay_real::<f64, _>("ellipe", |m: f64, _| {
        ellipe(if m.is_finite() { m.min(1.0) } else { 0.5 })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_there_is_none() {
    common::replay_real::<f64, _>("ellipk", |m, _| match ellipk(m) {
        Err(Error::NoValue { .. }) => Ok(1.0),
        other => other,
    });
}

/// The key of a row: the function and the bits of `a`, `a_im`, `b` and `b_im`.
type Key = (String, [u64; 4]);

/// The oracle value of a row as `(re, im)`, or its error.
type Value = Result<(f64, f64), Error>;

/// The oracle values of one fixture file, by key.
struct Oracle {
    map: HashMap<Key, Value>,
}

fn bits<T: Float>(field: &str) -> u64 {
    T::from_f64(opt(field).unwrap_or(0.0)).to_f64().to_bits()
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>("values");
        let c = |n: &str| t.col(n);
        let mut map = HashMap::new();
        for r in &t.rows {
            let key = ["a", "a_im", "b", "b_im"].map(|n| bits::<T>(&r[c(n)]));
            let v = if r[c("error")] == "-" {
                Ok((opt(&r[c("o")]).unwrap(), opt(&r[c("o_im")]).unwrap_or(0.0)))
            } else {
                Err(error_of(&r[c("error")]))
            };
            map.insert((r[c("function")].clone(), key), v);
        }
        Self { map }
    }

    fn get(&self, function: &str, key: [f64; 4]) -> Result<(f64, f64), Error> {
        self.map[&(function.to_string(), key.map(f64::to_bits))]
    }
}

const REAL: [&str; 8] = [
    "ellipk",
    "ellipe",
    "nome",
    "parameter_from_nome",
    "jacobi_sn",
    "jacobi_cn",
    "jacobi_dn",
    "jacobi_am",
];

const COMPLEX: [&str; 12] = [
    "jacobi_sn_complex",
    "jacobi_cn_complex",
    "jacobi_dn_complex",
    "theta1",
    "theta2",
    "theta3",
    "theta4",
    "eisenstein_e4",
    "eisenstein_e6",
    "modular_discriminant",
    "klein_j",
    "dedekind_eta",
];

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let (mut rows, mut error_rows) = (0, 0);
    let mut add = |r: common::Report| {
        rows += r.rows;
        error_rows += r.error_rows;
    };
    for function in REAL {
        add(common::replay_real::<T, _>(function, |a, b| {
            let key = [a.to_f64(), 0.0, b.to_f64(), 0.0];
            oracle.get(function, key).map(|(o, _)| T::from_f64(o))
        }));
    }
    for function in COMPLEX {
        add(common::replay_complex::<T, _>(function, |a, b| {
            let key = [a.re, a.im, b.re, b.im].map(Float::to_f64);
            oracle
                .get(function, key)
                .map(|(o, oi)| Complex::new(T::from_f64(o), T::from_f64(oi)))
        }));
    }
    (rows, error_rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f64>(), (1613, 113));
}

#[test]
fn helpers_accept_the_f32_oracle() {
    assert_eq!(helpers_accept_the_oracle::<f32>(), (1533, 143));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_complex_rejects_a_value_off_by_a_small_factor() {
    let oracle = Oracle::new::<f64>();
    common::replay_complex::<f64, _>("klein_j", |a, b| {
        let key = [a.re, a.im, b.re, b.im];
        oracle
            .get("klein_j", key)
            .map(|(o, oi)| Complex::new(o, oi).scale(1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_complex_rejects_the_wrong_error() {
    let oracle = Oracle::new::<f32>();
    common::replay_complex::<f32, _>("theta3", |a, b| {
        let key = [a.re, a.im, b.re, b.im].map(Float::to_f64);
        match oracle.get("theta3", key) {
            Err(Error::Unsupported { name, .. }) => Err(Error::InvalidInput {
                name,
                reason: "test",
            }),
            other => other.map(|(o, oi)| Complex::new(f32::from_f64(o), f32::from_f64(oi))),
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_reduce_rejects_a_wrong_eta_root() {
    common::replay_reduce::<f64, _>(|t| {
        reduce_tau(t).map(|mut r| {
            r.eta_root = (r.eta_root + 1) % 24;
            r
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_reduce_rejects_a_point_outside_the_domain() {
    common::replay_reduce::<f32, _>(|t| {
        reduce_tau(t).map(|mut r| {
            r.tau = Complex::new(r.tau.re + 1.0, r.tau.im);
            r
        })
    });
}
