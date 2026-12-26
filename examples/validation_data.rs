//! Prints, for each function, the number of fixture cases and the largest relative error.
//! `tools/validation_report.py` runs this example and writes docs/validation-report.json.
//! Output: one line for each function, `name<TAB>cases<TAB>largest relative error`.

#![expect(
    clippy::wildcard_imports,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "the example reads fixed fixture columns and prints its result"
)]
use ricemath_constants::*;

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

fn named(name: &str) -> (f64, Measured<f64>) {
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
        other => panic!("fixture function {other} is not known"),
    }
}

fn main() {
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
        let c = from_key(f[0]).unwrap();
        let i = stat("value", &mut rows);
        rows[i].1.add(err(value(c), f[1].parse().unwrap()));
    }
    for line in NAMED.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (v, m) = named(f[0]);
        let (want, sigma): (f64, f64) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let i = stat(f[0], &mut rows);
        rows[i].1.add(err(v, want));
        let i = stat(&format!("{}_u", f[0]), &mut rows);
        rows[i]
            .1
            .add(err(m.std_dev(), sigma).max(err(m.value(), want)));
    }
    for line in EARLIER.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = from_key(f[1]).unwrap();
        let year: u16 = f[2].parse().unwrap();
        let want: f64 = f[4].parse().unwrap();
        if f[0] == "value" {
            let sigma: f64 = f[5].parse().unwrap();
            let i = stat("value_in", &mut rows);
            rows[i].1.add(err(value_in(c, year).unwrap(), want));
            let i = stat("measured_in", &mut rows);
            let m = measured_in(c, year).unwrap();
            rows[i]
                .1
                .add(err(m.std_dev(), sigma).max(err(m.value(), want)));
        } else {
            let from: u16 = f[3].parse().unwrap();
            let i = stat("change_in_sigma", &mut rows);
            rows[i]
                .1
                .add(err(change_in_sigma(c, from, year).unwrap(), want));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, s) in rows {
        println!("{name}\t{}\t{:e}", s.cases, s.worst);
    }
}
