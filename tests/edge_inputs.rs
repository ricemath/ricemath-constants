//! Edge inputs for each plain function: the smallest and the largest whole numbers in each year argument, texts
//! that are empty or odd, lists of wrong length. The result is an error or a value without NaN, never a panic.
//! Functions with no argument (the named constants and their `_u` forms) are called and checked for NaN.
//! No function of this crate takes a floating-point argument, so there is no NaN input to refuse.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_constants::*;
use std::panic::catch_unwind;

const YEARS: [u16; 9] = [0, 1, 2009, 2010, 2014, 2018, 2022, 2023, u16::MAX];
const TEXTS: [&str; 8] = [
    "",
    " ",
    "\0",
    "\u{10FFFF}",
    "\t\t",
    "c",
    "NEUTRON MASS",
    "an extremely long text that no constant has in any of its names",
];

/// Runs the call; a panic gives the name of the function. A value must hold no NaN.
fn run<R: Debug, E: Debug>(name: &str, a: &str, call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}({a})"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}({a}) gave {text}");
    }
}

#[test]
fn plain_functions_with_a_year() {
    for c in list() {
        for year in YEARS {
            let a = format!("{c:?}, {year}");
            run("value_in", &a, || value_in(c, year));
            run("measured_in", &a, || measured_in(c, year));
            run("is_exact_in", &a, || is_exact_in(c, year));
            for to in YEARS {
                let a = format!("{c:?}, {year}, {to}");
                run("change_in_sigma", &a, || change_in_sigma(c, year, to));
            }
        }
    }
}

#[test]
fn plain_functions_with_a_constant() {
    for c in list() {
        let a = format!("{c:?}");
        for (name, x) in [
            ("value", value(c)),
            ("uncertainty", uncertainty(c)),
            ("relative_uncertainty", relative_uncertainty(c)),
        ] {
            assert!(!x.is_nan(), "{name}({a}) gave NaN");
        }
        run("measured", &a, || Ok::<_, ()>(measured(c)));
        run("is_exact", &a, || Ok::<_, ()>(is_exact(c)));
        for (name, text) in [("unit", unit(c)), ("name", name(c)), ("key", key(c))] {
            assert!(!text.contains("NaN"), "{name}({a}) gave {text}");
        }
    }
}

#[test]
fn plain_functions_with_a_text_and_lists_of_wrong_length() {
    for text in TEXTS {
        run("find", text, || find(text));
        run("from_key", text, || from_key(text));
        for len in [0, 1, 2, 3, 300] {
            let mut out = vec![Constant::Planck; len];
            let n = catch_unwind(AssertUnwindSafe(|| search(text, &mut out)))
                .unwrap_or_else(|_| panic!("panic in search({text:?}, len {len})"));
            assert!(n <= len, "search({text:?}, len {len}) wrote {n}");
        }
    }
}

#[test]
fn plain_functions_without_an_argument() {
    assert!(list().count() > 0);
    assert!(codata_year() > 0);
    assert!(!years().is_empty());
    let all = [
        ("speed_of_light", speed_of_light()),
        ("speed_of_light_u", speed_of_light_u().value()),
        ("planck", planck()),
        ("planck_u", planck_u().value()),
        ("reduced_planck", reduced_planck()),
        ("reduced_planck_u", reduced_planck_u().value()),
        ("elementary_charge", elementary_charge()),
        ("elementary_charge_u", elementary_charge_u().value()),
        ("boltzmann", boltzmann()),
        ("boltzmann_u", boltzmann_u().value()),
        ("avogadro", avogadro()),
        ("avogadro_u", avogadro_u().value()),
        ("gas_constant", gas_constant()),
        ("gas_constant_u", gas_constant_u().value()),
        ("gravitation", gravitation()),
        ("gravitation_u", gravitation_u().value()),
        ("electron_mass", electron_mass()),
        ("electron_mass_u", electron_mass_u().value()),
        ("proton_mass", proton_mass()),
        ("proton_mass_u", proton_mass_u().value()),
        ("neutron_mass", neutron_mass()),
        ("neutron_mass_u", neutron_mass_u().value()),
        ("atomic_mass_constant", atomic_mass_constant()),
        ("atomic_mass_constant_u", atomic_mass_constant_u().value()),
        ("fine_structure", fine_structure()),
        ("fine_structure_u", fine_structure_u().value()),
        ("vacuum_permittivity", vacuum_permittivity()),
        ("vacuum_permittivity_u", vacuum_permittivity_u().value()),
        ("vacuum_permeability", vacuum_permeability()),
        ("vacuum_permeability_u", vacuum_permeability_u().value()),
        ("stefan_boltzmann", stefan_boltzmann()),
        ("stefan_boltzmann_u", stefan_boltzmann_u().value()),
        ("rydberg", rydberg()),
        ("rydberg_u", rydberg_u().value()),
        ("bohr_radius", bohr_radius()),
        ("bohr_radius_u", bohr_radius_u().value()),
        ("bohr_magneton", bohr_magneton()),
        ("bohr_magneton_u", bohr_magneton_u().value()),
        ("faraday", faraday()),
        ("faraday_u", faraday_u().value()),
    ];
    for (name, x) in all {
        assert!(!x.is_nan(), "{name} gave NaN");
    }
}
