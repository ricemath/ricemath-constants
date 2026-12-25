//! Relations between the constants. The reference values come from `tools/oracle/codata_relations.py`.

use ricemath_constants::{Constant, is_exact, key, uncertainty, value};

const FIXTURE: &str = include_str!("data/codata_relations.tsv");

fn find(k: &str) -> Constant {
    *Constant::ALL
        .iter()
        .find(|c| key(**c) == k)
        .unwrap_or_else(|| panic!("fixture key {k} is not a constant"))
}

fn rows(kind: &str) -> impl Iterator<Item = (Constant, f64, &'static str)> + '_ {
    FIXTURE.lines().skip(1).filter_map(move |line| {
        let f: Vec<&str> = line.split('\t').collect();
        (f[2] == kind).then(|| (find(f[0]), f[1].parse::<f64>().unwrap(), f[3]))
    })
}

#[test]
fn the_defining_constants_are_exact() {
    let mut n = 0;
    for (c, expected, _) in rows("defining") {
        assert!(is_exact(c), "{} must be exact", key(c));
        assert_eq!(uncertainty(c), 0.0);
        assert_eq!(value(c), expected, "{}", key(c));
        n += 1;
    }
    assert_eq!(n, 5);
}

#[test]
fn exact_constants_that_a_formula_gives_agree_with_the_oracle() {
    // Tolerance: 1e-15 relative (the exact value rounded one time to f64).
    let mut n = 0;
    for (c, expected, formula) in rows("exact") {
        assert!(is_exact(c), "{} must be exact", key(c));
        let rel = ((value(c) - expected) / expected).abs();
        assert!(
            rel < 1e-15,
            "{} ({formula}): relative difference {rel}",
            key(c)
        );
        n += 1;
    }
    assert!(n >= 20);
}

#[test]
fn hbar_is_h_over_two_pi_and_r_is_na_k() {
    let hbar = value(find("planck")) / (2.0 * core::f64::consts::PI);
    assert!(((value(find("hbar")) - hbar) / hbar).abs() < 1e-15);
    let r = value(find("avogadro_constant")) * value(find("boltzmann_constant"));
    assert!(((value(find("molar_gas_constant")) - r) / r).abs() < 1e-15);
}

#[test]
fn constants_that_a_formula_gives_differ_by_less_than_the_standard_uncertainty() {
    // Tolerance: strictly less than the standard uncertainty of the table value.
    let mut n = 0;
    for (c, expected, formula) in rows("derived") {
        let diff = (value(c) - expected).abs();
        assert!(
            diff < uncertainty(c),
            "{} ({formula}): difference {diff} is not below {}",
            key(c),
            uncertainty(c)
        );
        n += 1;
    }
    assert!(n >= 20);
}
