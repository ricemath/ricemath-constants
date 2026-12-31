//! Prints, for each function, the number of fixture cases and the largest relative error.
//! `tools/validation_report.py` runs this example and writes docs/validation-report.json.
//! Output: one line for each function, `name<TAB>cases<TAB>largest relative error`.

#![expect(
    clippy::print_stdout,
    reason = "the validation report consumes this example's standard output"
)]

use ricemath_constants::{
    Measured, atomic_mass_constant, atomic_mass_constant_u, avogadro, avogadro_u, bohr_magneton,
    bohr_magneton_u, bohr_radius, bohr_radius_u, boltzmann, boltzmann_u, change_in_sigma,
    electron_mass, electron_mass_u, elementary_charge, elementary_charge_u, faraday, faraday_u,
    fine_structure, fine_structure_u, from_key, gas_constant, gas_constant_u, gravitation,
    gravitation_u, measured_in, neutron_mass, neutron_mass_u, planck, planck_u, proton_mass,
    proton_mass_u, reduced_planck, reduced_planck_u, rydberg, rydberg_u, speed_of_light,
    speed_of_light_u, stefan_boltzmann, stefan_boltzmann_u, vacuum_permeability,
    vacuum_permeability_u, vacuum_permittivity, vacuum_permittivity_u, value, value_in,
};

const RELATIONS: &str = include_str!("../tests/data/codata_relations.tsv");
const NAMED: &str = include_str!("../tests/data/named_constants.tsv");
const EARLIER: &str = include_str!("../tests/data/earlier_years.tsv");

/// Relative error; the absolute error when the reference is zero.
fn err(got: f64, want: f64) -> f64 {
    let d = (got - want).abs();
    if want == 0.0 { d } else { d / want.abs() }
}

#[derive(Default)]
struct Stat {
    cases: usize,
    worst: f64,
}

impl Stat {
    fn add(&mut self, e: f64) {
        self.cases += 1;
        if e > self.worst {
            self.worst = e;
        }
    }
}

fn named(name: &str) -> Option<(f64, Measured<f64>)> {
    Some(match name {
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
        _ => return None,
    })
}

fn column<'a>(fields: &[&'a str], i: usize) -> Result<&'a str, &'static str> {
    fields.get(i).copied().ok_or("missing fixture column")
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut rows: Vec<(String, Stat)> = Vec::new();
    let stat = |name: &str, rows: &mut Vec<(String, Stat)>| -> usize {
        if let Some(i) = rows.iter().position(|r| r.0 == name) {
            i
        } else {
            rows.push((name.to_string(), Stat::default()));
            rows.len() - 1
        }
    };

    for line in RELATIONS.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = from_key(column(&f, 0)?)?;
        let i = stat("value", &mut rows);
        rows.get_mut(i)
            .ok_or("missing statistic")?
            .1
            .add(err(value(c), column(&f, 1)?.parse()?));
    }
    for line in NAMED.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (v, m) = named(column(&f, 0)?).ok_or("unknown fixture function")?;
        let (want, sigma): (f64, f64) = (column(&f, 2)?.parse()?, column(&f, 3)?.parse()?);
        let i = stat(column(&f, 0)?, &mut rows);
        rows.get_mut(i)
            .ok_or("missing statistic")?
            .1
            .add(err(v, want));
        let i = stat(&format!("{}_u", column(&f, 0)?), &mut rows);
        rows.get_mut(i)
            .ok_or("missing statistic")?
            .1
            .add(err(m.std_dev(), sigma).max(err(m.value(), want)));
    }
    for line in EARLIER.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = from_key(column(&f, 1)?)?;
        let year: u16 = column(&f, 2)?.parse()?;
        let want: f64 = column(&f, 4)?.parse()?;
        if column(&f, 0)? == "value" {
            let sigma: f64 = column(&f, 5)?.parse()?;
            let i = stat("value_in", &mut rows);
            rows.get_mut(i)
                .ok_or("missing statistic")?
                .1
                .add(err(value_in(c, year)?, want));
            let i = stat("measured_in", &mut rows);
            let m = measured_in(c, year)?;
            rows.get_mut(i)
                .ok_or("missing statistic")?
                .1
                .add(err(m.std_dev(), sigma).max(err(m.value(), want)));
        } else {
            let from: u16 = column(&f, 3)?.parse()?;
            let i = stat("change_in_sigma", &mut rows);
            rows.get_mut(i)
                .ok_or("missing statistic")?
                .1
                .add(err(change_in_sigma(c, from, year)?, want));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, s) in rows {
        println!("{name}\t{}\t{:e}", s.cases, s.worst);
    }
    Ok(())
}
