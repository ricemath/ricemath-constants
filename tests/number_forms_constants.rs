//! Number forms of lookup, named constants, and earlier adjustments.

use ricemath_constants::{Constant, change_in_sigma_f32, measured_in_f32, value_in_f32};

#[test]
fn year_forms_keep_plain_errors() {
    let c = Constant::Planck;
    assert_eq!(
        value_in_f32(c, 2018).unwrap_err(),
        ricemath_constants::value_in(c, 2018).unwrap_err()
    );
    assert_eq!(
        measured_in_f32(c, 2018),
        ricemath_constants::measured_in(c, 2018)
    );
    assert_eq!(
        change_in_sigma_f32(c, 2022, 2014).unwrap_err(),
        ricemath_constants::change_in_sigma(c, 2022, 2014).unwrap_err()
    );
}

#[test]
fn every_module_list_has_complete_forms_and_reasons() {
    for (text, count) in [
        (include_str!("../docs/number-forms/lookup.tsv"), 5),
        (include_str!("../docs/number-forms/named.tsv"), 20),
        (include_str!("../docs/number-forms/years.tsv"), 5),
    ] {
        assert!(!text.contains('?'));
        let rows: Vec<_> = text.lines().skip(1).collect();
        assert_eq!(rows.len(), count);
        for row in rows {
            let cells: Vec<_> = row.split('\t').collect();
            let [
                name,
                plain,
                single,
                uncertain,
                ratio,
                integer,
                formula,
                example,
                reason,
            ] = cells.as_slice()
            else {
                panic!("invalid number-form row: {row}");
            };
            assert!(
                formula.is_empty(),
                "{name}: table lookups have no exact formula"
            );
            assert_eq!(*ratio, "-", "{name}: there is no real input");
            assert_eq!(*integer, "-", "{name}: there is no real input");
            assert!(!reason.is_empty(), "{name}: explain absent forms");
            if *plain == "yes" {
                assert_eq!(*single, "rounded");
                assert!(!example.is_empty(), "{name}: f32 form needs an example");
                assert!(reason.contains("no real parameter"));
                if *uncertain == "-" {
                    assert!(reason.contains("uncertain:"), "{name}: explain uncertainty");
                }
            } else {
                assert_eq!((*single, *uncertain), ("-", "-"));
                assert_eq!(*reason, "no real number");
            }
        }
    }
}

#[test]
fn year_forms_cover_every_constant_and_adjustment() {
    for c in ricemath_constants::list() {
        for year in ricemath_constants::years() {
            assert_eq!(
                measured_in_f32(c, *year),
                ricemath_constants::measured_in(c, *year)
            );
            match (
                value_in_f32(c, *year),
                ricemath_constants::value_in(c, *year),
            ) {
                (Ok(single), Ok(plain)) => {
                    let error = (f64::from(single) - plain).abs();
                    let limit =
                        f64::from(f32::EPSILON) * plain.abs() + f64::from(f32::MIN_POSITIVE);
                    assert!(error <= limit, "{c:?}, {year}: f32 rounding");
                }
                (Err(single), Err(plain)) => assert_eq!(single, plain),
                pair => panic!("{c:?}, {year}: forms disagree: {pair:?}"),
            }
            for to_year in ricemath_constants::years() {
                match (
                    change_in_sigma_f32(c, *year, *to_year),
                    ricemath_constants::change_in_sigma(c, *year, *to_year),
                ) {
                    (Ok(single), Ok(plain)) => {
                        let error = (f64::from(single) - plain).abs();
                        let limit =
                            f64::from(f32::EPSILON) * plain.abs() + f64::from(f32::MIN_POSITIVE);
                        assert!(error <= limit, "{c:?}, {year}, {to_year}: f32 rounding");
                    }
                    (Err(single), Err(plain)) => assert_eq!(single, plain),
                    pair => panic!("{c:?}, {year}, {to_year}: forms disagree: {pair:?}"),
                }
            }
        }
    }
}
