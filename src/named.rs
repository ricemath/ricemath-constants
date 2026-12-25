//! Named functions with no argument for the common constants.

use crate::Measured;
use crate::table_2022::{Constant, TABLE};

/// The SI value of the planck, in J Hz-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::planck(), value(Constant::Planck));
/// ```
#[must_use]
pub const fn planck() -> f64 {
    TABLE[Constant::Planck as usize].value
}

/// The planck as a [`Measured`] number, in J Hz-1.
///
/// Valid range: none. Errors: none.
///
/// # Examples
/// ```
/// let m = ricemath_constants::planck_u();
/// assert_eq!(m.value(), ricemath_constants::planck());
/// ```
pub fn planck_u() -> Measured<f64> {
    crate::measured(Constant::Planck)
}

/// The SI value of the hbar, in J s.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::reduced_planck(), value(Constant::Hbar));
/// ```
#[must_use]
pub const fn reduced_planck() -> f64 {
    TABLE[Constant::Hbar as usize].value
}

/// The hbar as a [`Measured`] number, in J s.
///
/// Valid range: none. Errors: none.
///
/// # Examples
/// ```
/// let m = ricemath_constants::reduced_planck_u();
/// assert_eq!(m.value(), ricemath_constants::reduced_planck());
/// ```
pub fn reduced_planck_u() -> Measured<f64> {
    crate::measured(Constant::Hbar)
}

/// The SI value of the proton mass, in kg.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::proton_mass(), value(Constant::ProtonMass));
/// ```
#[must_use]
pub const fn proton_mass() -> f64 {
    TABLE[Constant::ProtonMass as usize].value
}

/// The proton mass as a [`Measured`] number, in kg.
///
/// Valid range: none. Errors: none.
///
/// # Examples
/// ```
/// let m = ricemath_constants::proton_mass_u();
/// assert_eq!(m.value(), ricemath_constants::proton_mass());
/// ```
pub fn proton_mass_u() -> Measured<f64> {
    crate::measured(Constant::ProtonMass)
}

/// The SI value of the bohr radius, in m.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::bohr_radius(), value(Constant::BohrRadius));
/// ```
#[must_use]
pub const fn bohr_radius() -> f64 {
    TABLE[Constant::BohrRadius as usize].value
}

/// The bohr radius as a [`Measured`] number, in m.
///
/// Valid range: none. Errors: none.
///
/// # Examples
/// ```
/// let m = ricemath_constants::bohr_radius_u();
/// assert_eq!(m.value(), ricemath_constants::bohr_radius());
/// ```
pub fn bohr_radius_u() -> Measured<f64> {
    crate::measured(Constant::BohrRadius)
}
