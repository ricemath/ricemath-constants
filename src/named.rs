//! Named functions with no argument for the common constants.
#![expect(
    clippy::indexing_slicing,
    reason = "each named function reads a fixed row of the table by its variant"
)]

use crate::Measured;
use crate::table_2022::{Constant, TABLE};

/// The SI value of the speed of light in vacuum, in m s-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#speed_of_light`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::speed_of_light(), value(Constant::SpeedOfLight));
/// ```
#[must_use]
pub const fn speed_of_light() -> f64 {
    TABLE[Constant::SpeedOfLight as usize].value
}

/// The speed of light in vacuum as a [`Measured`] number, in m s-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `speed_of_light`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::speed_of_light_u();
/// assert_eq!(m.value(), ricemath_constants::speed_of_light());
/// ```
#[must_use]
pub fn speed_of_light_u() -> Measured<f64> {
    crate::measured(Constant::SpeedOfLight)
}

/// The SI value of the Planck constant, in J Hz-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#planck`.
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

/// The Planck constant as a [`Measured`] number, in J Hz-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `planck`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::planck_u();
/// assert_eq!(m.value(), ricemath_constants::planck());
/// ```
#[must_use]
pub fn planck_u() -> Measured<f64> {
    crate::measured(Constant::Planck)
}

/// The SI value of the reduced Planck constant, in J s.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#reduced_planck`.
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

/// The reduced Planck constant as a [`Measured`] number, in J s.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `reduced_planck`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::reduced_planck_u();
/// assert_eq!(m.value(), ricemath_constants::reduced_planck());
/// ```
#[must_use]
pub fn reduced_planck_u() -> Measured<f64> {
    crate::measured(Constant::Hbar)
}

/// The SI value of the elementary charge, in C.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#elementary_charge`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::elementary_charge(), value(Constant::ElementaryCharge));
/// ```
#[must_use]
pub const fn elementary_charge() -> f64 {
    TABLE[Constant::ElementaryCharge as usize].value
}

/// The elementary charge as a [`Measured`] number, in C.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `elementary_charge`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::elementary_charge_u();
/// assert_eq!(m.value(), ricemath_constants::elementary_charge());
/// ```
#[must_use]
pub fn elementary_charge_u() -> Measured<f64> {
    crate::measured(Constant::ElementaryCharge)
}

/// The SI value of the Boltzmann constant, in J K-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#boltzmann`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::boltzmann(), value(Constant::BoltzmannConstant));
/// ```
#[must_use]
pub const fn boltzmann() -> f64 {
    TABLE[Constant::BoltzmannConstant as usize].value
}

/// The Boltzmann constant as a [`Measured`] number, in J K-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `boltzmann`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::boltzmann_u();
/// assert_eq!(m.value(), ricemath_constants::boltzmann());
/// ```
#[must_use]
pub fn boltzmann_u() -> Measured<f64> {
    crate::measured(Constant::BoltzmannConstant)
}

/// The SI value of the Avogadro constant, in mol-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#avogadro`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::avogadro(), value(Constant::AvogadroConstant));
/// ```
#[must_use]
pub const fn avogadro() -> f64 {
    TABLE[Constant::AvogadroConstant as usize].value
}

/// The Avogadro constant as a [`Measured`] number, in mol-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `avogadro`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::avogadro_u();
/// assert_eq!(m.value(), ricemath_constants::avogadro());
/// ```
#[must_use]
pub fn avogadro_u() -> Measured<f64> {
    crate::measured(Constant::AvogadroConstant)
}

/// The SI value of the molar gas constant, in J mol-1 K-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#gas_constant`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::gas_constant(), value(Constant::MolarGasConstant));
/// ```
#[must_use]
pub const fn gas_constant() -> f64 {
    TABLE[Constant::MolarGasConstant as usize].value
}

/// The molar gas constant as a [`Measured`] number, in J mol-1 K-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `gas_constant`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::gas_constant_u();
/// assert_eq!(m.value(), ricemath_constants::gas_constant());
/// ```
#[must_use]
pub fn gas_constant_u() -> Measured<f64> {
    crate::measured(Constant::MolarGasConstant)
}

/// The SI value of the Newtonian constant of gravitation, in m3 kg-1 s-2.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#gravitation`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::gravitation(), value(Constant::NewtonianGravitation));
/// ```
#[must_use]
pub const fn gravitation() -> f64 {
    TABLE[Constant::NewtonianGravitation as usize].value
}

/// The Newtonian constant of gravitation as a [`Measured`] number, in m3 kg-1 s-2.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `gravitation`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::gravitation_u();
/// assert_eq!(m.value(), ricemath_constants::gravitation());
/// ```
#[must_use]
pub fn gravitation_u() -> Measured<f64> {
    crate::measured(Constant::NewtonianGravitation)
}

/// The SI value of the electron mass, in kg.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#electron_mass`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::electron_mass(), value(Constant::ElectronMass));
/// ```
#[must_use]
pub const fn electron_mass() -> f64 {
    TABLE[Constant::ElectronMass as usize].value
}

/// The electron mass as a [`Measured`] number, in kg.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `electron_mass`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::electron_mass_u();
/// assert_eq!(m.value(), ricemath_constants::electron_mass());
/// ```
#[must_use]
pub fn electron_mass_u() -> Measured<f64> {
    crate::measured(Constant::ElectronMass)
}

/// The SI value of the proton mass, in kg.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#proton_mass`.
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
/// # References
///
/// Same method as `proton_mass`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::proton_mass_u();
/// assert_eq!(m.value(), ricemath_constants::proton_mass());
/// ```
#[must_use]
pub fn proton_mass_u() -> Measured<f64> {
    crate::measured(Constant::ProtonMass)
}

/// The SI value of the neutron mass, in kg.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#neutron_mass`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::neutron_mass(), value(Constant::NeutronMass));
/// ```
#[must_use]
pub const fn neutron_mass() -> f64 {
    TABLE[Constant::NeutronMass as usize].value
}

/// The neutron mass as a [`Measured`] number, in kg.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `neutron_mass`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::neutron_mass_u();
/// assert_eq!(m.value(), ricemath_constants::neutron_mass());
/// ```
#[must_use]
pub fn neutron_mass_u() -> Measured<f64> {
    crate::measured(Constant::NeutronMass)
}

/// The SI value of the atomic mass constant, in kg.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#atomic_mass_constant`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::atomic_mass_constant(), value(Constant::AtomicMassConstant));
/// ```
#[must_use]
pub const fn atomic_mass_constant() -> f64 {
    TABLE[Constant::AtomicMassConstant as usize].value
}

/// The atomic mass constant as a [`Measured`] number, in kg.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `atomic_mass_constant`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::atomic_mass_constant_u();
/// assert_eq!(m.value(), ricemath_constants::atomic_mass_constant());
/// ```
#[must_use]
pub fn atomic_mass_constant_u() -> Measured<f64> {
    crate::measured(Constant::AtomicMassConstant)
}

/// The SI value of the fine-structure constant, in 1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#fine_structure`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::fine_structure(), value(Constant::FineStructureConstant));
/// ```
#[must_use]
pub const fn fine_structure() -> f64 {
    TABLE[Constant::FineStructureConstant as usize].value
}

/// The fine-structure constant as a [`Measured`] number, in 1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `fine_structure`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::fine_structure_u();
/// assert_eq!(m.value(), ricemath_constants::fine_structure());
/// ```
#[must_use]
pub fn fine_structure_u() -> Measured<f64> {
    crate::measured(Constant::FineStructureConstant)
}

/// The SI value of the vacuum electric permittivity, in F m-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#vacuum_permittivity`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::vacuum_permittivity(), value(Constant::Epsilon0));
/// ```
#[must_use]
pub const fn vacuum_permittivity() -> f64 {
    TABLE[Constant::Epsilon0 as usize].value
}

/// The vacuum electric permittivity as a [`Measured`] number, in F m-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `vacuum_permittivity`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::vacuum_permittivity_u();
/// assert_eq!(m.value(), ricemath_constants::vacuum_permittivity());
/// ```
#[must_use]
pub fn vacuum_permittivity_u() -> Measured<f64> {
    crate::measured(Constant::Epsilon0)
}

/// The SI value of the vacuum magnetic permeability, in N A-2.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#vacuum_permeability`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::vacuum_permeability(), value(Constant::Mu0));
/// ```
#[must_use]
pub const fn vacuum_permeability() -> f64 {
    TABLE[Constant::Mu0 as usize].value
}

/// The vacuum magnetic permeability as a [`Measured`] number, in N A-2.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `vacuum_permeability`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::vacuum_permeability_u();
/// assert_eq!(m.value(), ricemath_constants::vacuum_permeability());
/// ```
#[must_use]
pub fn vacuum_permeability_u() -> Measured<f64> {
    crate::measured(Constant::Mu0)
}

/// The SI value of the Stefan-Boltzmann constant, in W m-2 K-4.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#stefan_boltzmann`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::stefan_boltzmann(), value(Constant::StefanBoltzmannConstant));
/// ```
#[must_use]
pub const fn stefan_boltzmann() -> f64 {
    TABLE[Constant::StefanBoltzmannConstant as usize].value
}

/// The Stefan-Boltzmann constant as a [`Measured`] number, in W m-2 K-4.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `stefan_boltzmann`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::stefan_boltzmann_u();
/// assert_eq!(m.value(), ricemath_constants::stefan_boltzmann());
/// ```
#[must_use]
pub fn stefan_boltzmann_u() -> Measured<f64> {
    crate::measured(Constant::StefanBoltzmannConstant)
}

/// The SI value of the Rydberg constant, in m-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#rydberg`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::rydberg(), value(Constant::RydbergConstant));
/// ```
#[must_use]
pub const fn rydberg() -> f64 {
    TABLE[Constant::RydbergConstant as usize].value
}

/// The Rydberg constant as a [`Measured`] number, in m-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `rydberg`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::rydberg_u();
/// assert_eq!(m.value(), ricemath_constants::rydberg());
/// ```
#[must_use]
pub fn rydberg_u() -> Measured<f64> {
    crate::measured(Constant::RydbergConstant)
}

/// The SI value of the Bohr radius, in m.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#bohr_radius`.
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

/// The Bohr radius as a [`Measured`] number, in m.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `bohr_radius`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::bohr_radius_u();
/// assert_eq!(m.value(), ricemath_constants::bohr_radius());
/// ```
#[must_use]
pub fn bohr_radius_u() -> Measured<f64> {
    crate::measured(Constant::BohrRadius)
}

/// The SI value of the Bohr magneton, in J T-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#bohr_magneton`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::bohr_magneton(), value(Constant::BohrMagneton));
/// ```
#[must_use]
pub const fn bohr_magneton() -> f64 {
    TABLE[Constant::BohrMagneton as usize].value
}

/// The Bohr magneton as a [`Measured`] number, in J T-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `bohr_magneton`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::bohr_magneton_u();
/// assert_eq!(m.value(), ricemath_constants::bohr_magneton());
/// ```
#[must_use]
pub fn bohr_magneton_u() -> Measured<f64> {
    crate::measured(Constant::BohrMagneton)
}

/// The SI value of the Faraday constant, in C mol-1.
///
/// Valid range: none, there is no argument. Errors: none.
///
/// # References
///
/// Mohr et al. (2024), CODATA Recommended Values of the Fundamental Physical Constants: 2022, Table XXXIII (constants; read directly).
/// Method: `docs/methods/named.md#faraday`.
///
/// # Examples
/// ```
/// use ricemath_constants::{value, Constant};
/// assert_eq!(ricemath_constants::faraday(), value(Constant::FaradayConstant));
/// ```
#[must_use]
pub const fn faraday() -> f64 {
    TABLE[Constant::FaradayConstant as usize].value
}

/// The Faraday constant as a [`Measured`] number, in C mol-1.
///
/// Valid range: none. Errors: none.
///
/// # References
///
/// Same method as `faraday`.
///
/// # Examples
/// ```
/// let m = ricemath_constants::faraday_u();
/// assert_eq!(m.value(), ricemath_constants::faraday());
/// ```
#[must_use]
pub fn faraday_u() -> Measured<f64> {
    crate::measured(Constant::FaradayConstant)
}

#[rustfmt::skip]
#[path = "generated/named.rs"]
mod forms;
pub use forms::*;
