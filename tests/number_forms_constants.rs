//! Number forms of lookup, named constants, and earlier adjustments.

use ricemath_constants::{Constant, change_in_sigma_f32, measured_in_f32, value_in_f32};

#[test]
fn year_forms_keep_plain_errors() {
    let c = Constant::Planck;
    assert_eq!(
        value_in_f32(c, 2018).unwrap_err(),
        ricemath_constants::value_in(c, 2018).unwrap_err()
    );
    assert_eq!(measured_in_f32(c, 2018), ricemath_constants::measured_in(c, 2018));
    assert_eq!(
        change_in_sigma_f32(c, 2022, 2014).unwrap_err(),
        ricemath_constants::change_in_sigma(c, 2022, 2014).unwrap_err()
    );
}
