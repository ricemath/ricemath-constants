//! The measured-value type is the one of `ricemath-core`.

use num_core::Fraction;
use ricemath_constants::{Measured, UncertainError, planck_u};

#[test]
fn a_shared_measured_value_is_the_type_of_a_u_function() {
    // No conversion: the result of a `_u` function is the shared type.
    let shared: num_core::measured::Measured<f64> = planck_u();
    assert_eq!(shared, Measured::exact(planck_u().value()));
    let again: Measured<f64> = shared;
    assert_eq!(again.std_dev(), 0.0);
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn the_shared_error_changes_into_the_library_error_with_the_same_text() {
    fn make() -> Result<Measured<f64>, UncertainError> {
        Ok(Measured::new(1.0, -1.0)?)
    }
    let error = make().unwrap_err();
    assert_eq!(error, UncertainError::BadStdDev { input: "" });
    assert_eq!(error.to_string(), "std_dev is negative, infinite or NaN");
}
