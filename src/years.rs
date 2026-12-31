//! The constants of the earlier CODATA adjustments (2014 and 2010) beside the adjustment of 2022.
//!
//! The adjustment of 2018 is not in the library.

use crate::table_2010::TABLE_2010;
use crate::table_2014::TABLE_2014;
use crate::table_2022::{Constant, Entry};
use crate::{Error, Measured, entry, key};

/// The years of the adjustments that the library has, from the oldest to the newest.
const YEARS: [u16; 3] = [2010, 2014, 2022];

/// The years of the CODATA adjustments that the library has, from the oldest to the newest.
/// The adjustment of 2018 is not in the library.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/years.md#years`.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_constants::years(), &[2010, 2014, 2022]);
/// ```
#[must_use]
pub fn years() -> &'static [u16] {
    &YEARS
}

fn bad_year(input: &'static str) -> Error {
    Error::OutOfRange {
        input,
        rule: "the library has no adjustment of this year, see `years()`",
    }
}

/// Value and standard uncertainty of a constant in one adjustment.
fn row(c: Constant, year: u16, input: &'static str) -> Result<(f64, f64), Error> {
    let table: &[(&str, f64, f64)] = match year {
        2010 => &TABLE_2010,
        2014 => &TABLE_2014,
        2022 => {
            let e: &Entry = entry(c);
            return Ok((e.value, e.uncertainty));
        }
        _ => return Err(bad_year(input)),
    };
    let k = key(c);
    table
        .iter()
        .find(|r| r.0 == k)
        .map(|r| (r.1, r.2))
        .ok_or(Error::OutOfRange {
            input: "c",
            rule: "the constant is not in the adjustment of this year",
        })
}

/// The value of a constant in the adjustment of `year`, in the unit of [`unit()`](crate::unit).
///
/// Valid range: `year` is one of [`years()`]; `c` is a constant that the adjustment has.
///
/// # Errors
/// [`Error::OutOfRange`] names `year` when the library has no such adjustment, and names `c` when the
/// adjustment has no such constant. No input makes it panic.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Mohr et al. (2015), CODATA Recommended Values of the Fundamental Physical Constants: 2014, Table II (constants; read directly).
/// Mohr et al. (2012), CODATA Recommended Values of the Fundamental Physical Constants: 2010, Table XLI (constants; read directly).
/// Method: `docs/methods/years.md#value_in`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value_in, Constant};
/// assert_eq!(value_in(Constant::Planck, 2014), Ok(6.626_070_04e-34));
/// assert!(value_in(Constant::Planck, 2018).is_err());
/// ```
pub fn value_in(c: Constant, year: u16) -> Result<f64, Error> {
    row(c, year, "year").map(|r| r.0)
}

/// The constant as a [`Measured`] number in the adjustment of `year`: its value and standard uncertainty.
///
/// Valid range: as for [`value_in`].
///
/// # Errors
/// As for [`value_in`]. No input makes it panic.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Mohr et al. (2015), CODATA Recommended Values of the Fundamental Physical Constants: 2014, Table II (constants; read directly).
/// Mohr et al. (2012), CODATA Recommended Values of the Fundamental Physical Constants: 2010, Table XLI (constants; read directly).
/// Method: `docs/methods/years.md#measured_in`.
///
/// # Examples
/// ```
/// use ricemath_constants::{measured_in, Constant};
/// let m = measured_in(Constant::Planck, 2014).unwrap();
/// assert_eq!(m.std_dev(), 8.1e-42);
/// ```
pub fn measured_in(c: Constant, year: u16) -> Result<Measured<f64>, Error> {
    let (v, u) = row(c, year, "year")?;
    if u > 0.0 {
        Ok(Measured::new(v, u).unwrap_or(Measured::exact(v)))
    } else {
        Ok(Measured::exact(v))
    }
}

/// True when the constant is exact in the adjustment of `year`.
///
/// Valid range: as for [`value_in`].
///
/// # Errors
/// As for [`value_in`]. No input makes it panic.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Mohr et al. (2015), CODATA Recommended Values of the Fundamental Physical Constants: 2014, Table II (constants; read directly).
/// Mohr et al. (2012), CODATA Recommended Values of the Fundamental Physical Constants: 2010, Table XLI (constants; read directly).
/// Method: `docs/methods/years.md#is_exact_in`.
///
/// # Examples
/// ```
/// use ricemath_constants::{is_exact_in, Constant};
/// assert_eq!(is_exact_in(Constant::Planck, 2014), Ok(false));
/// assert_eq!(is_exact_in(Constant::Planck, 2022), Ok(true));
/// ```
pub fn is_exact_in(c: Constant, year: u16) -> Result<bool, Error> {
    row(c, year, "year").map(|r| r.1 == 0.0)
}

/// The change of a constant between two adjustments, in units of the standard uncertainty of the
/// earlier value: `(value in to_year - value in from_year) / uncertainty in from_year`. It has no unit.
///
/// Valid range: both years are in [`years()`]; the constant is in both adjustments; it is not exact
/// in `from_year`.
///
/// # Errors
/// [`Error::OutOfRange`] names `from_year`, `to_year` or `c`. It names `from_year` also when the constant is
/// exact in that year, because the division would have no meaning. No input makes it panic.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/years.md#change_in_sigma`.
///
/// # Examples
/// ```
/// use ricemath_constants::{change_in_sigma, Constant};
/// let s = change_in_sigma(Constant::Planck, 2010, 2014).unwrap();
/// assert!(s.is_finite());
/// assert!(change_in_sigma(Constant::Planck, 2022, 2014).is_err());
/// ```
pub fn change_in_sigma(c: Constant, from_year: u16, to_year: u16) -> Result<f64, Error> {
    let (v0, u0) = row(c, from_year, "from_year")?;
    let (v1, _) = row(c, to_year, "to_year")?;
    if u0 > 0.0 {
        Ok((v1 - v0) / u0)
    } else {
        Err(Error::OutOfRange {
            input: "from_year",
            rule: "the constant is exact in that year, so it has no uncertainty to divide by",
        })
    }
}

#[rustfmt::skip]
#[path = "generated/years.rs"]
mod forms;
pub use forms::*;
