//! Lookup and named functions. Reference values come from `tools/oracle/named_constants.py`.

use ricemath_constants::*;

const FIXTURE: &str = include_str!("data/named_constants.tsv");

fn call(name: &str) -> (f64, Measured<f64>) {
    match name {
        "speed_of_light" => (speed_of_light(), speed_of_light_u()),
        "planck" => (planck(), planck_u()),
        "reduced_planck" => (reduced_planck(), reduced_planck_u()),
        "elementary_charge" => (elementary_charge(), elementary_charge_u()),
        "boltzmann" => (boltzmann(), boltzmann_u()),
        "avogadro" => (avogadro(), avogadro_u()),
        "gas_constant" => (gas_constant(), gas_constant_u()),
        "gravitation" => (gravitation(), gravitation_u()),
        "electron_mass" => (electron_mass(), electron_mass_u()),
        "proton_mass" => (proton_mass(), proton_mass_u()),
        "neutron_mass" => (neutron_mass(), neutron_mass_u()),
        "atomic_mass_constant" => (atomic_mass_constant(), atomic_mass_constant_u()),
        "fine_structure" => (fine_structure(), fine_structure_u()),
        "vacuum_permittivity" => (vacuum_permittivity(), vacuum_permittivity_u()),
        "vacuum_permeability" => (vacuum_permeability(), vacuum_permeability_u()),
        "stefan_boltzmann" => (stefan_boltzmann(), stefan_boltzmann_u()),
        "rydberg" => (rydberg(), rydberg_u()),
        "bohr_radius" => (bohr_radius(), bohr_radius_u()),
        "bohr_magneton" => (bohr_magneton(), bohr_magneton_u()),
        "faraday" => (faraday(), faraday_u()),
        other => panic!("fixture function {other} is not tested"),
    }
}

#[test]
fn named_functions_agree_with_the_oracle() {
    let mut n = 0;
    for line in FIXTURE.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let expected: f64 = f[2].parse().unwrap();
        let sigma: f64 = f[3].parse().unwrap();
        let (v, m) = call(f[0]);
        // The value is the digits of the document rounded to f64: relative error below 1e-15.
        assert!((v - expected).abs() <= 1e-15 * expected.abs(), "{}", f[0]);
        assert_eq!(m.value(), v, "{}", f[0]);
        assert!(
            (m.std_dev() - sigma).abs() <= 1e-15 * sigma.abs().max(1e-300),
            "{}",
            f[0]
        );
        assert_eq!(find(f[1]).map(value), Ok(v), "{}", f[0]);
        n += 1;
    }
    assert_eq!(n, 20);
}

#[test]
fn find_orders_key_symbol_name_and_ignores_case() {
    assert_eq!(find("speed_of_light"), Ok(Constant::SpeedOfLight));
    assert_eq!(find("SPEED_OF_LIGHT"), Ok(Constant::SpeedOfLight));
    for (s, c) in [
        ("c", Constant::SpeedOfLight),
        ("h", Constant::Planck),
        ("hbar", Constant::Hbar),
        ("e", Constant::ElementaryCharge),
        ("k_B", Constant::BoltzmannConstant),
        ("N_A", Constant::AvogadroConstant),
        ("R", Constant::MolarGasConstant),
        ("G", Constant::NewtonianGravitation),
        ("Speed Of Light In Vacuum", Constant::SpeedOfLight),
    ] {
        assert_eq!(find(s), Ok(c), "{s}");
    }
}

#[test]
fn find_error_names_the_text() {
    for bad in ["", "no such constant", "c c", "\u{0}", "é"] {
        let e = find(bad).unwrap_err();
        assert_eq!(e, LookupError::NotFound { text: bad });
    }
    assert!(format!("{}", find("zzz").unwrap_err()).contains("zzz"));
    assert!(from_key("Planck").is_err());
    assert_eq!(from_key("planck"), Ok(Constant::Planck));
}

#[test]
fn no_alias_is_ambiguous_and_every_alias_resolves() {
    for line in include_str!("../spec/aliases.tsv").lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = find(f[0]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(key(c), f[1], "{}", f[0]);
    }
}

#[test]
fn search_fills_the_slice_and_counts() {
    let mut out = [Constant::SpeedOfLight; 300];
    assert_eq!(search("", &mut out), 226);
    let n = search("NEUTRON MASS", &mut out);
    assert!(out[..n].contains(&Constant::NeutronMass));
    assert_eq!(search("zzzz", &mut out), 0);
    let mut small = [Constant::SpeedOfLight; 3];
    assert_eq!(search("mass", &mut small), 3);
    assert_eq!(search("mass", &mut []), 0);
    assert!(search("k_b", &mut out) >= 1);
}

#[test]
fn list_and_year() {
    assert_eq!(list().count(), 226);
    assert_eq!(list().next(), Some(Constant::SpeedOfLight));
    assert_eq!(codata_year(), 2022);
}

#[test]
#[expect(
    clippy::float_cmp_const,
    reason = "the test compares an exact constant"
)]
fn named_functions_are_const() {
    const C: f64 = speed_of_light();
    assert_eq!(C, 299_792_458.0);
}
