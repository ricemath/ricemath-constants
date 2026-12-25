//! The named functions with no constant argument, and their `_u` forms.

use crate::{RM_CONSTANTS_OK, null, rm_constants_detail, store};

macro_rules! named {
    ($plain:ident, $f:ident, $with:ident, $fu:ident) => {
        /// The value of the constant of that name, as `rm_constants_value` gives it.
        #[unsafe(no_mangle)]
        pub extern "C" fn $plain(out: *mut f64, detail: *mut rm_constants_detail) -> i32 {
            check!(detail, out);
            store(out, ricemath_constants::$f());
            RM_CONSTANTS_OK
        }

        /// The value and standard uncertainty of the constant of that name, as `rm_constants_measured` gives them.
        #[unsafe(no_mangle)]
        pub extern "C" fn $with(
            value: *mut f64,
            std_dev: *mut f64,
            detail: *mut rm_constants_detail,
        ) -> i32 {
            check!(detail, value, std_dev);
            let m = ricemath_constants::$fu();
            store(value, m.value());
            store(std_dev, m.std_dev());
            RM_CONSTANTS_OK
        }
    };
}

named!(
    rm_constants_speed_of_light,
    speed_of_light,
    rm_constants_speed_of_light_u,
    speed_of_light_u
);
named!(rm_constants_planck, planck, rm_constants_planck_u, planck_u);
named!(
    rm_constants_reduced_planck,
    reduced_planck,
    rm_constants_reduced_planck_u,
    reduced_planck_u
);
named!(
    rm_constants_elementary_charge,
    elementary_charge,
    rm_constants_elementary_charge_u,
    elementary_charge_u
);
named!(
    rm_constants_boltzmann,
    boltzmann,
    rm_constants_boltzmann_u,
    boltzmann_u
);
named!(
    rm_constants_avogadro,
    avogadro,
    rm_constants_avogadro_u,
    avogadro_u
);
named!(
    rm_constants_gas_constant,
    gas_constant,
    rm_constants_gas_constant_u,
    gas_constant_u
);
named!(
    rm_constants_gravitation,
    gravitation,
    rm_constants_gravitation_u,
    gravitation_u
);
named!(
    rm_constants_electron_mass,
    electron_mass,
    rm_constants_electron_mass_u,
    electron_mass_u
);
named!(
    rm_constants_proton_mass,
    proton_mass,
    rm_constants_proton_mass_u,
    proton_mass_u
);
named!(
    rm_constants_neutron_mass,
    neutron_mass,
    rm_constants_neutron_mass_u,
    neutron_mass_u
);
named!(
    rm_constants_atomic_mass_constant,
    atomic_mass_constant,
    rm_constants_atomic_mass_constant_u,
    atomic_mass_constant_u
);
named!(
    rm_constants_fine_structure,
    fine_structure,
    rm_constants_fine_structure_u,
    fine_structure_u
);
named!(
    rm_constants_vacuum_permittivity,
    vacuum_permittivity,
    rm_constants_vacuum_permittivity_u,
    vacuum_permittivity_u
);
named!(
    rm_constants_vacuum_permeability,
    vacuum_permeability,
    rm_constants_vacuum_permeability_u,
    vacuum_permeability_u
);
named!(
    rm_constants_stefan_boltzmann,
    stefan_boltzmann,
    rm_constants_stefan_boltzmann_u,
    stefan_boltzmann_u
);
named!(
    rm_constants_rydberg,
    rydberg,
    rm_constants_rydberg_u,
    rydberg_u
);
named!(
    rm_constants_bohr_radius,
    bohr_radius,
    rm_constants_bohr_radius_u,
    bohr_radius_u
);
named!(
    rm_constants_bohr_magneton,
    bohr_magneton,
    rm_constants_bohr_magneton_u,
    bohr_magneton_u
);
named!(
    rm_constants_faraday,
    faraday,
    rm_constants_faraday_u,
    faraday_u
);
