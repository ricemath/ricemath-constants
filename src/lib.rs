//! Physical constants of the CODATA adjustments with their standard uncertainty, unit and an exact flag. `no_std`.
#![no_std]

/// Returns the input unchanged, including signed zero and non-finite values.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_constants::identity(2.0), 2.0);
/// ```
#[must_use]
pub const fn identity(value: f64) -> f64 {
    value
}
