//! The table and the types.

use ricemath_constants::{
    Constant, Error, Measured, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    is_exact, key, measured, name, relative_uncertainty, uncertainty, unit, value,
};

#[test]
fn every_constant_has_a_finite_row() {
    for c in Constant::ALL {
        assert!(value(c).is_finite() && value(c) != 0.0, "{}", key(c));
        assert!(
            uncertainty(c).is_finite() && uncertainty(c) >= 0.0,
            "{}",
            key(c)
        );
        assert_eq!(is_exact(c), uncertainty(c) == 0.0, "{}", key(c));
        assert!(!name(c).is_empty() && !unit(c).is_empty() && !key(c).is_empty());
        let r = relative_uncertainty(c);
        assert!((0.0..1.0).contains(&r), "{}", key(c));
        let m = measured(c);
        assert_eq!(m.value(), value(c));
        assert_eq!(m.std_dev(), uncertainty(c));
    }
}

#[test]
fn keys_are_unique_snake_case() {
    for (i, a) in Constant::ALL.iter().enumerate() {
        assert!(
            key(*a)
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        );
        for b in &Constant::ALL[i + 1..] {
            assert_ne!(key(*a), key(*b));
        }
    }
}

#[test]
fn relative_uncertainty_is_the_quotient() {
    let c = Constant::ElectronMass;
    assert_eq!(relative_uncertainty(c), uncertainty(c) / value(c).abs());
    assert_eq!(relative_uncertainty(Constant::Planck), 0.0);
}

#[test]
fn measured_new_refuses_a_bad_std_dev() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            Measured::new(1.0, bad),
            Err(num_core::measured::UncertainError::BadStdDev { input: "" })
        );
    }
    assert_eq!(Measured::new(f64::NAN, 0.0).unwrap().std_dev(), 0.0);
    assert_eq!(Measured::exact(2.0).std_dev(), 0.0);
}

#[test]
fn messages_name_the_input() {
    assert_eq!(
        UncertainError::BadStdDev { input: "" }.to_string(),
        "std_dev is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "mass" }.to_string(),
        "std_dev of input `mass` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
        .to_string(),
        "correlation matrix is not symmetric"
    );
    let u = Unavailable { reason: "seam" };
    assert_eq!(
        UncertainError::Unavailable(u).to_string(),
        "unavailable: seam"
    );
    let e = Error::NotFinite { input: "x" };
    assert_eq!(UncertainError::from(e).to_string(), e.to_string());
    let w = Warning {
        kind: WarningKind::NearLimit,
        input: "x",
    };
    let r = Uncertain {
        value: 1.5,
        std_dev: 0.5,
        warning: Some(w),
    };
    assert_eq!(r.to_string(), "1.5 +/- 0.5 (warning: near_limit: x)");
    let r = Uncertain {
        value: 1.5,
        std_dev: 0.5,
        warning: None,
    };
    assert_eq!(r.to_string(), "1.5 +/- 0.5");
}
