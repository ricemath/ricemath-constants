//! The adjustments of 2014 and 2010. Reference values come from `tools/oracle/earlier_years.py`.

#![allow(clippy::many_single_char_names)] // the fixture columns are f[0]..f[5]

use ricemath_constants::*;

const FIXTURE: &str = include_str!("data/earlier_years.tsv");

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * want.abs()
}

#[test]
fn values_and_uncertainties_agree_with_the_oracle() {
    let mut n = 0;
    for line in FIXTURE.lines().skip(1).filter(|l| l.starts_with("value")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = from_key(f[1]).unwrap();
        let year: u16 = f[2].parse().unwrap();
        let (want, sigma): (f64, f64) = (f[4].parse().unwrap(), f[5].parse().unwrap());
        // The oracle has 50 digits; the crate has an f64: relative error below 1e-15.
        let v = value_in(c, year).unwrap();
        assert!(close(v, want, 1e-15), "{} {year}", f[1]);
        let m = measured_in(c, year).unwrap();
        assert_eq!(m.value(), v);
        assert!(
            close(m.std_dev(), sigma, 1e-15) || sigma == 0.0,
            "{} {year}",
            f[1]
        );
        assert_eq!(is_exact_in(c, year), Ok(sigma == 0.0), "{} {year}", f[1]);
        n += 1;
    }
    assert!(n > 480, "{n} rows");
}

#[test]
fn change_in_sigma_agrees_with_the_oracle() {
    let mut n = 0;
    for line in FIXTURE.lines().skip(1).filter(|l| l.starts_with("sigma")) {
        let f: Vec<&str> = line.split('\t').collect();
        let c = from_key(f[1]).unwrap();
        let (to, from): (u16, u16) = (f[2].parse().unwrap(), f[3].parse().unwrap());
        let want: f64 = f[4].parse().unwrap();
        let got = change_in_sigma(c, from, to).unwrap();
        // The two f64 values each have a relative error below 1.2e-16; their difference, divided by
        // the uncertainty, has an absolute error below 3e-16 * |value| / uncertainty.
        let (v0, u0) = (
            value_in(c, from).unwrap(),
            measured_in(c, from).unwrap().std_dev(),
        );
        let tolerance = 3e-16 * v0.abs() / u0 + 1e-12 * want.abs();
        assert!((got - want).abs() <= tolerance, "{} {from} {to}", f[1]);
        n += 1;
    }
    assert!(n > 300, "{n} rows");
}

#[test]
fn the_years_are_listed_and_2018_is_not() {
    assert_eq!(years(), &[2010, 2014, 2022]);
    assert!(!years().contains(&2018));
    assert_eq!(
        value_in(Constant::Planck, 2022),
        Ok(value(Constant::Planck))
    );
}

#[test]
fn planck_and_boltzmann_are_not_exact_in_2014_and_exact_in_2022() {
    for c in [Constant::Planck, Constant::BoltzmannConstant] {
        assert_eq!(is_exact_in(c, 2014), Ok(false));
        assert_eq!(is_exact_in(c, 2010), Ok(false));
        assert_eq!(is_exact_in(c, 2022), Ok(true));
        assert!(measured_in(c, 2014).unwrap().std_dev() > 0.0);
        assert_eq!(measured_in(c, 2022).unwrap().std_dev(), 0.0);
    }
}

#[test]
fn a_year_that_the_library_does_not_have_names_the_argument() {
    for year in [0, 2009, 2018, 2019, u16::MAX] {
        for e in [
            value_in(Constant::Planck, year).unwrap_err(),
            measured_in(Constant::Planck, year).unwrap_err(),
            is_exact_in(Constant::Planck, year).unwrap_err(),
        ] {
            assert!(matches!(e, Error::OutOfRange { input: "year", .. }), "{e}");
        }
    }
    assert!(matches!(
        change_in_sigma(Constant::Planck, 2018, 2014),
        Err(Error::OutOfRange {
            input: "from_year",
            ..
        })
    ));
    assert!(matches!(
        change_in_sigma(Constant::Planck, 2014, 2018),
        Err(Error::OutOfRange {
            input: "to_year",
            ..
        })
    ));
}

#[test]
fn a_constant_that_a_year_does_not_have_names_the_argument() {
    // The 2022 adjustment has constants that the earlier ones do not have.
    let c = Constant::Mu0Over4pi1e7;
    assert!(value_in(c, 2022).is_ok());
    for year in [2014, 2010] {
        assert!(matches!(
            value_in(c, year),
            Err(Error::OutOfRange { input: "c", .. })
        ));
        assert!(matches!(
            measured_in(c, year),
            Err(Error::OutOfRange { input: "c", .. })
        ));
        assert!(matches!(
            is_exact_in(c, year),
            Err(Error::OutOfRange { input: "c", .. })
        ));
    }
    assert!(matches!(
        change_in_sigma(c, 2014, 2022),
        Err(Error::OutOfRange { input: "c", .. })
    ));
}

#[test]
fn change_in_sigma_of_an_exact_earlier_value_names_from_year() {
    let e = change_in_sigma(Constant::SpeedOfLight, 2014, 2022).unwrap_err();
    assert!(matches!(
        e,
        Error::OutOfRange {
            input: "from_year",
            ..
        }
    ));
    assert!(e.to_string().contains("from_year"));
    // No change in the same year.
    assert_eq!(change_in_sigma(Constant::Planck, 2014, 2014), Ok(0.0));
}

#[test]
fn every_value_is_finite_and_no_call_panics() {
    for year in [2010, 2014, 2022] {
        for c in Constant::ALL {
            if let Ok(v) = value_in(c, year) {
                assert!(v.is_finite() && v != 0.0, "{} {year}", key(c));
            }
            for to in [2010, 2014, 2022] {
                if let Ok(s) = change_in_sigma(c, year, to) {
                    assert!(s.is_finite(), "{} {year} {to}", key(c));
                }
            }
        }
    }
}
