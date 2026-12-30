//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_constants::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        value(Constant::Planck);
        value(Constant::ElectronMass);
        uncertainty(Constant::ElectronMass);
        relative_uncertainty(Constant::ElectronMass);
        relative_uncertainty(Constant::Planck);
        unit(Constant::ElectronMass);
        is_exact(Constant::Planck);
        is_exact(Constant::NewtonianGravitation);
        measured(Constant::ProtonMass);
        name(Constant::ProtonMass);
        key(Constant::ProtonMass);
        find("m_e");
        find("nothing");
        from_key("planck");
        from_key("Planck");
        with(&[Constant::Planck; 4], |out| search("neutron", out));
        with(&[Constant::Planck; 0], |out| search("neutron", out));
        list().count();
        codata_year();
        years();
        value_in(Constant::ElectronMass, 2010);
        value_in(Constant::ElectronMass, 2014);
        value_in(Constant::ElectronMass, 2022);
        value_in(Constant::ElectronMass, 2018);
        measured_in(Constant::ElectronMass, 2014);
        is_exact_in(Constant::Planck, 2014);
        is_exact_in(Constant::Planck, 2022);
        change_in_sigma(Constant::ElectronMass, 2010, 2014);
        change_in_sigma(Constant::ProtonMass, 2014, 2022);
        change_in_sigma(Constant::Planck, 2022, 2014);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        speed_of_light();
        speed_of_light_u();
        planck();
        planck_u();
        reduced_planck();
        reduced_planck_u();
        elementary_charge();
        elementary_charge_u();
        boltzmann();
        boltzmann_u();
        avogadro();
        avogadro_u();
        gas_constant();
        gas_constant_u();
        gravitation();
        gravitation_u();
        electron_mass();
        electron_mass_u();
        proton_mass();
        proton_mass_u();
        neutron_mass();
        neutron_mass_u();
        atomic_mass_constant();
        atomic_mass_constant_u();
        fine_structure();
        fine_structure_u();
        vacuum_permittivity();
        vacuum_permittivity_u();
        vacuum_permeability();
        vacuum_permeability_u();
        stefan_boltzmann();
        stefan_boltzmann_u();
        rydberg();
        rydberg_u();
        bohr_radius();
        bohr_radius_u();
        bohr_magneton();
        bohr_magneton_u();
        faraday();
        faraday_u();
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
