//! Named functions with no argument for the common constants.

use crate::Measured;
use crate::table_2022::{Constant, TABLE};

macro_rules! named {
    ($f:ident, $fu:ident, $v:ident, $unit:literal, $what:literal) => {
        #[doc = concat!("The SI value of the ", $what, ", in ", $unit, ".\n\nValid range: none, there is no argument. Errors: none.\n\n# Examples\n```\nassert_eq!(ricemath_constants::", stringify!($f), "(), ricemath_constants::value(ricemath_constants::Constant::", stringify!($v), "));\n```")]
        #[must_use]
        pub const fn $f() -> f64 {
            TABLE[Constant::$v as usize].value
        }

        #[doc = concat!("The ", $what, " as a [`Measured`] number, in ", $unit, ".\n\nValid range: none. Errors: none.\n\n# Examples\n```\nlet m = ricemath_constants::", stringify!($fu), "();\nassert_eq!(m.value(), ricemath_constants::", stringify!($f), "());\n```")]
        pub fn $fu() -> Measured<f64> {
            crate::measured(Constant::$v)
        }
    };
}

named!(
    speed_of_light,
    speed_of_light_u,
    SpeedOfLight,
    "m s-1",
    "speed of light"
);
named!(planck, planck_u, Planck, "J Hz-1", "planck");
named!(reduced_planck, reduced_planck_u, Hbar, "J s", "hbar");
named!(
    elementary_charge,
    elementary_charge_u,
    ElementaryCharge,
    "C",
    "elementary charge"
);
named!(
    boltzmann,
    boltzmann_u,
    BoltzmannConstant,
    "J K-1",
    "boltzmann constant"
);
named!(
    avogadro,
    avogadro_u,
    AvogadroConstant,
    "mol-1",
    "avogadro constant"
);
named!(
    gas_constant,
    gas_constant_u,
    MolarGasConstant,
    "J mol-1 K-1",
    "molar gas constant"
);
named!(
    gravitation,
    gravitation_u,
    NewtonianGravitation,
    "m3 kg-1 s-2",
    "newtonian gravitation"
);
named!(
    electron_mass,
    electron_mass_u,
    ElectronMass,
    "kg",
    "electron mass"
);
named!(proton_mass, proton_mass_u, ProtonMass, "kg", "proton mass");
named!(
    neutron_mass,
    neutron_mass_u,
    NeutronMass,
    "kg",
    "neutron mass"
);
named!(
    atomic_mass_constant,
    atomic_mass_constant_u,
    AtomicMassConstant,
    "kg",
    "atomic mass constant"
);
named!(
    fine_structure,
    fine_structure_u,
    FineStructureConstant,
    "1",
    "fine structure constant"
);
named!(
    vacuum_permittivity,
    vacuum_permittivity_u,
    Epsilon0,
    "F m-1",
    "epsilon 0"
);
named!(
    vacuum_permeability,
    vacuum_permeability_u,
    Mu0,
    "N A-2",
    "mu 0"
);
named!(
    stefan_boltzmann,
    stefan_boltzmann_u,
    StefanBoltzmannConstant,
    "W m-2 K-4",
    "stefan boltzmann constant"
);
named!(
    rydberg,
    rydberg_u,
    RydbergConstant,
    "m-1",
    "rydberg constant"
);
named!(bohr_radius, bohr_radius_u, BohrRadius, "m", "bohr radius");
named!(
    bohr_magneton,
    bohr_magneton_u,
    BohrMagneton,
    "J T-1",
    "bohr magneton"
);
named!(
    faraday,
    faraday_u,
    FaradayConstant,
    "C mol-1",
    "faraday constant"
);
