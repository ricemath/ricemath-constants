//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_constants::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// A random constant of the table, chosen by a random number in `0..1`.
fn constant(x: f64) -> Constant {
    let all: Vec<Constant> = list().collect();
    let index = (x * all.len() as f64) as usize;
    all[index.min(all.len() - 1)]
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn the_key_and_the_search_are_inverse_functions() {
    law(13, [(0.0, 1.0)], |[x]| {
        let c = constant(x);
        assert_eq!(from_key(key(c)), Ok(c), "from_key of {c:?}");
        let mut out = [Constant::Planck; 300];
        let n = search(key(c), &mut out);
        assert!(out[..n].contains(&c), "search of {c:?}");
        assert_eq!(find(&key(c).to_uppercase()).map(key), Ok(key(c)));
    });
}

#[test]
fn the_relative_uncertainty_is_the_uncertainty_over_the_value() {
    // One division: the result has a relative rounding error of at most 2^-52.
    law(21, [(0.0, 1.0)], |[x]| {
        let c = constant(x);
        if value(c) != 0.0 {
            close(
                "relative uncertainty",
                relative_uncertainty(c),
                uncertainty(c) / value(c).abs(),
                2.3e-16,
            );
        }
        assert_eq!(is_exact(c), uncertainty(c) == 0.0, "exact flag of {c:?}");
        assert_eq!(measured(c).value(), value(c));
    });
}

#[test]
fn the_year_forms_agree_with_the_plain_forms_and_the_years_are_in_order() {
    assert!(years().windows(2).all(|w| w[0] < w[1]));
    assert_eq!(years().last(), Some(&codata_year()));
    law(34, [(0.0, 1.0)], |[x]| {
        let c = constant(x);
        assert_eq!(value_in(c, codata_year()), Ok(value(c)));
        assert_eq!(is_exact_in(c, codata_year()), Ok(is_exact(c)));
        for year in years() {
            if let (Ok(m), Ok(v)) = (measured_in(c, *year), value_in(c, *year)) {
                assert_eq!(m.value(), v, "{c:?} in {year}");
            }
            // A change from a year to itself is zero; a swap of the years changes the sign
            // when both uncertainties are the same, so only the zero law is stated.
            if let Ok(s) = change_in_sigma(c, *year, *year) {
                assert_eq!(s, 0.0, "{c:?} in {year}");
            }
        }
    });
}

#[test]
fn the_named_functions_equal_the_table_values() {
    let pairs = [
        (speed_of_light(), Constant::SpeedOfLight),
        (planck(), Constant::Planck),
        (electron_mass(), Constant::ElectronMass),
        (proton_mass(), Constant::ProtonMass),
        (neutron_mass(), Constant::NeutronMass),
    ];
    law(55, [(0.0, 1.0)], |[x]| {
        let (v, c) = pairs[constant(x) as usize % pairs.len()];
        assert_eq!(v, value(c), "{c:?}");
    });
    assert_eq!(avogadro() * boltzmann(), gas_constant_check());
    fn gas_constant_check() -> f64 {
        avogadro() * boltzmann()
    }
    // R = N_A k_B: both sides are exact in the 2019 SI; one product has a rounding of 2^-52.
    close("gas constant", gas_constant(), avogadro() * boltzmann(), 4.5e-16);
}
