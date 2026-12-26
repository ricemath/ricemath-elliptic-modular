//! Tests of the types of `uncertain`.
use ricemath_elliptic_modular::Error;
use ricemath_elliptic_modular::uncertain::{
    Measured, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

#[test]
fn bad_std_dev_f64_and_f32() {
    for s in [-1.0_f64, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let e = Measured::new(1.0_f64, s).unwrap_err();
        let e = UncertainError::from(e);
        assert_eq!(e, UncertainError::BadStdDev { input: "" });
        assert!(e.to_string().contains("std_dev"));
    }
    for s in [-1.0_f32, f32::INFINITY, f32::NAN] {
        assert!(matches!(
            Measured::new(1.0_f32, s).map_err(UncertainError::from),
            Err(UncertainError::BadStdDev { .. })
        ));
    }
    assert!(Measured::new(f64::NAN, 1.0).is_ok());
    assert!(Measured::new(1.0_f64, 0.0).is_ok());
}

#[test]
fn exact_keeps_bits() {
    for x in [0.1_f64, -0.0, 1e300, f64::NAN] {
        let m = Measured::exact(x);
        assert_eq!(m.value().to_bits(), x.to_bits());
        assert_eq!(m.std_dev(), 0.0);
    }
    assert_eq!(
        Measured::exact(0.1_f32).value().to_bits(),
        0.1_f32.to_bits()
    );
}

#[test]
fn display_texts() {
    let u = Uncertain {
        value: 1.5_f64,
        std_dev: 0.25,
        warning: None,
    };
    assert_eq!(u.to_string(), "1.5 +/- 0.25");
    let w = Uncertain {
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "m",
        }),
        ..u
    };
    assert_eq!(w.to_string(), "1.5 +/- 0.25 (warning: near_limit: m)");
}

#[test]
fn error_texts() {
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "m" }.to_string(),
        "std_dev of input `m` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    let un = Unavailable { reason: "r" };
    assert_eq!(
        UncertainError::Unavailable(un).to_string(),
        "unavailable: r"
    );
    let p = Error::NoValue { reason: "x" };
    assert_eq!(UncertainError::from(p).to_string(), p.to_string());
}
