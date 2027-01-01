//! Physical constants of the CODATA adjustments with their standard uncertainty, unit and an exact flag. `no_std`.
//!
//! Each constant is a variant of [`Constant`]. The plain functions give one number; [`measured`] gives the
//! value with its standard deviation, ready for a calculation with uncertainty.
//!
//! # Examples
//! ```
//! use ricemath_constants::{value, Constant};
//! assert_eq!(value(Constant::SpeedOfLight), 299_792_458.0);
//! ```
//!
//! These functions take a constant and no real number, so they have no `_u` or `_propagate` form.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
#![no_std]
#![forbid(unsafe_code)]
#![expect(
    clippy::indexing_slicing,
    reason = "a variant is its own index into the table"
)]

pub mod batch;
mod error;
mod lookup;
mod named;
mod number;
mod table_2010;
mod table_2014;
mod table_2022;
mod uncertain;
mod years;

pub use error::Error;
pub use lookup::{LookupError, codata_year, find, from_key, list, search};
pub use named::*;
pub use number::ExactNumber;
pub use table_2022::Constant;
pub use uncertain::{
    Budget, Field, Fraction, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind,
};
pub use years::{
    change_in_sigma, change_in_sigma_f32, is_exact_in, measured_in, measured_in_f32, value_in,
    value_in_f32, years,
};

use table_2022::{Entry, TABLE};

fn entry(c: Constant) -> &'static Entry {
    // A variant is its own index: the table has one row for each variant, in order.
    &TABLE[c as usize]
}

/// The recommended value of a constant, in the unit of [`unit()`].
///
/// Valid range: any constant. Errors: none, and no input makes it panic.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#value`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(value(Constant::Planck), 6.626_070_15e-34);
/// ```
#[must_use]
pub fn value(c: Constant) -> f64 {
    entry(c).value
}

/// The standard uncertainty of a constant, in the unit of [`unit()`]. It is 0 for an exact constant.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#uncertainty`.
///
/// # Examples
/// ```
/// use ricemath_constants::{uncertainty, Constant};
/// assert_eq!(uncertainty(Constant::Planck), 0.0);
/// assert!(uncertainty(Constant::FineStructureConstant) > 0.0);
/// ```
#[must_use]
pub fn uncertainty(c: Constant) -> f64 {
    entry(c).uncertainty
}

/// The relative standard uncertainty: `uncertainty / |value|`, a number with no unit. It is 0 for an exact constant.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lib.md#relative_uncertainty`.
///
/// # Examples
/// ```
/// use ricemath_constants::{relative_uncertainty, Constant};
/// let r = relative_uncertainty(Constant::FineStructureConstant);
/// assert!(r > 1.0e-10 && r < 2.0e-10);
/// ```
#[must_use]
pub fn relative_uncertainty(c: Constant) -> f64 {
    let e = entry(c);
    if e.value.abs() > 0.0 {
        e.uncertainty / e.value.abs()
    } else {
        0.0
    }
}

/// The unit of a constant as the document prints it, in ASCII (`J Hz-1`). A number with no unit gives `1`.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#unit`.
///
/// # Examples
/// ```
/// use ricemath_constants::{unit, Constant};
/// assert_eq!(unit(Constant::SpeedOfLight), "m s-1");
/// ```
#[must_use]
pub fn unit(c: Constant) -> &'static str {
    entry(c).unit
}

/// True when the constant is exact: it has no uncertainty.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#is_exact`.
///
/// # Examples
/// ```
/// use ricemath_constants::{is_exact, Constant};
/// assert!(is_exact(Constant::BoltzmannConstant));
/// assert!(!is_exact(Constant::ElectronMass));
/// ```
#[must_use]
pub fn is_exact(c: Constant) -> bool {
    entry(c).exact
}

/// The constant as a [`Measured`] number: its value and its standard uncertainty.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#measured`.
///
/// # Examples
/// ```
/// use ricemath_constants::{measured, Constant};
/// let m = measured(Constant::ElectronMass);
/// assert!(m.std_dev() > 0.0 && m.value() > 9.1e-31);
/// ```
#[must_use]
pub fn measured(c: Constant) -> Measured<f64> {
    let e = entry(c);
    if e.exact {
        Measured::exact(e.value)
    } else {
        // The standard uncertainty of the table is finite and positive, so `new` cannot refuse it.
        Measured::new(e.value, e.uncertainty).unwrap_or(Measured::exact(e.value))
    }
}

/// The name of a constant, in plain words.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/lib.md#name`.
///
/// # Examples
/// ```
/// use ricemath_constants::{name, Constant};
/// assert_eq!(name(Constant::SpeedOfLight), "speed of light in vacuum");
/// ```
#[must_use]
pub fn name(c: Constant) -> &'static str {
    entry(c).name
}

/// The key of a constant: its name in snake case, as in `spec/constants.tsv`.
///
/// Valid range: any constant. Errors: none.
///
/// # References
///
/// Defined by this library (definition); see the method section.
/// Method: `docs/methods/lib.md#key`.
///
/// # Examples
/// ```
/// use ricemath_constants::{key, Constant};
/// assert_eq!(key(Constant::SpeedOfLight), "speed_of_light");
/// ```
#[must_use]
pub fn key(c: Constant) -> &'static str {
    entry(c).key
}
