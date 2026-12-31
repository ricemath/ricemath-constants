//! The C exports against the Rust functions and the fixtures of `tests/data/`.

use core::ffi::c_char;
use core::ptr::{null, null_mut};
use ricemath_constants as rm;
use ricemath_constants_capi::*;

const NAMED: &str = include_str!("../../tests/data/named_constants.tsv");
const TABLE: &str = include_str!("../../tests/data/codata_relations.tsv");
const YEARS: &str = include_str!("../../tests/data/earlier_years.tsv");

type Detail = rm_constants_detail;

fn detail() -> Detail {
    Detail {
        kind: -1,
        argument: [0; ARGUMENT_SIZE],
        reason: [0; REASON_SIZE],
    }
}

fn text(a: &[c_char]) -> String {
    a.iter()
        .take_while(|c| **c != 0)
        .map(|c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn index(key: &str) -> u32 {
    let mut out = u32::MAX;
    assert_eq!(
        rm_constants_from_key(key.as_ptr().cast(), key.len(), &raw mut out, null_mut()),
        0
    );
    out
}

fn named_pair(
    name: &str,
) -> (
    extern "C" fn(*mut f64, *mut Detail) -> i32,
    extern "C" fn(*mut f64, *mut f64, *mut Detail) -> i32,
    f64,
    rm::Measured<f64>,
) {
    macro_rules! pick {
        ($($n:ident, $a:ident, $b:ident, $f:ident, $fu:ident);+ $(;)?) => {
            match name { $( stringify!($n) => ($a, $b, rm::$f(), rm::$fu()), )+ other => panic!("{other}") }
        };
    }
    pick!(
        speed_of_light, rm_constants_speed_of_light, rm_constants_speed_of_light_u, speed_of_light, speed_of_light_u;
        planck, rm_constants_planck, rm_constants_planck_u, planck, planck_u;
        reduced_planck, rm_constants_reduced_planck, rm_constants_reduced_planck_u, reduced_planck, reduced_planck_u;
        elementary_charge, rm_constants_elementary_charge, rm_constants_elementary_charge_u, elementary_charge, elementary_charge_u;
        boltzmann, rm_constants_boltzmann, rm_constants_boltzmann_u, boltzmann, boltzmann_u;
        avogadro, rm_constants_avogadro, rm_constants_avogadro_u, avogadro, avogadro_u;
        gas_constant, rm_constants_gas_constant, rm_constants_gas_constant_u, gas_constant, gas_constant_u;
        gravitation, rm_constants_gravitation, rm_constants_gravitation_u, gravitation, gravitation_u;
        electron_mass, rm_constants_electron_mass, rm_constants_electron_mass_u, electron_mass, electron_mass_u;
        proton_mass, rm_constants_proton_mass, rm_constants_proton_mass_u, proton_mass, proton_mass_u;
        neutron_mass, rm_constants_neutron_mass, rm_constants_neutron_mass_u, neutron_mass, neutron_mass_u;
        atomic_mass_constant, rm_constants_atomic_mass_constant, rm_constants_atomic_mass_constant_u, atomic_mass_constant, atomic_mass_constant_u;
        fine_structure, rm_constants_fine_structure, rm_constants_fine_structure_u, fine_structure, fine_structure_u;
        vacuum_permittivity, rm_constants_vacuum_permittivity, rm_constants_vacuum_permittivity_u, vacuum_permittivity, vacuum_permittivity_u;
        vacuum_permeability, rm_constants_vacuum_permeability, rm_constants_vacuum_permeability_u, vacuum_permeability, vacuum_permeability_u;
        stefan_boltzmann, rm_constants_stefan_boltzmann, rm_constants_stefan_boltzmann_u, stefan_boltzmann, stefan_boltzmann_u;
        rydberg, rm_constants_rydberg, rm_constants_rydberg_u, rydberg, rydberg_u;
        bohr_radius, rm_constants_bohr_radius, rm_constants_bohr_radius_u, bohr_radius, bohr_radius_u;
        bohr_magneton, rm_constants_bohr_magneton, rm_constants_bohr_magneton_u, bohr_magneton, bohr_magneton_u;
        faraday, rm_constants_faraday, rm_constants_faraday_u, faraday, faraday_u;
    )
}

#[test]
fn every_public_function_has_an_export() {
    let header = include_str!("../include/ricemath_constants.h");
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../src");
    let mut n = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        for line in source.lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            if let Some(rest) = rest {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                assert!(
                    header.contains(&format!("rm_constants_{name}(")),
                    "no export for {name} ({path:?})"
                );
                n += 1;
            }
        }
    }
    assert!(n >= 58, "{n} public functions");
}

#[test]
fn named_fixture_has_the_same_bits_as_rust() {
    let mut n = 0;
    for line in NAMED.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (plain, with, v, m) = named_pair(f[0]);
        let (mut got, mut value, mut sd) = (0.0, 0.0, 0.0);
        assert_eq!(plain(&raw mut got, null_mut()), 0);
        assert_eq!(got.to_bits(), v.to_bits(), "{}", f[0]);
        assert_eq!(with(&raw mut value, &raw mut sd, null_mut()), 0);
        assert_eq!(value.to_bits(), m.value().to_bits());
        assert_eq!(sd.to_bits(), m.std_dev().to_bits());
        let expected: f64 = f[2].parse().unwrap();
        assert!((got - expected).abs() <= 1e-15 * expected.abs(), "{}", f[0]);
        let mut found = u32::MAX;
        assert_eq!(
            rm_constants_find(f[1].as_ptr().cast(), f[1].len(), &raw mut found, null_mut()),
            0
        );
        assert_eq!(
            Some(found as usize),
            rm::list().position(|c| c == rm::find(f[1]).unwrap())
        );
        n += 1;
    }
    assert!(n >= 20);
}

#[test]
fn table_fixture_has_the_same_bits_as_rust() {
    let mut n = 0;
    type TextFunction = extern "C" fn(u32, *mut c_char, usize, *mut usize, *mut Detail) -> i32;
    for line in TABLE.lines().skip(1) {
        let key = line.split('\t').next().unwrap();
        let c = rm::from_key(key).unwrap();
        let i = index(key);
        let (mut v, mut u, mut r, mut sd, mut x) = (0.0, 0.0, 0.0, 0.0, -1);
        assert_eq!(rm_constants_value(i, &raw mut v, null_mut()), 0);
        assert_eq!(rm_constants_uncertainty(i, &raw mut u, null_mut()), 0);
        assert_eq!(
            rm_constants_relative_uncertainty(i, &raw mut r, null_mut()),
            0
        );
        assert_eq!(rm_constants_is_exact(i, &raw mut x, null_mut()), 0);
        assert_eq!(
            rm_constants_measured(i, &raw mut v, &raw mut sd, null_mut()),
            0
        );
        assert_eq!(v.to_bits(), rm::value(c).to_bits(), "{key}");
        assert_eq!(u.to_bits(), rm::uncertainty(c).to_bits());
        assert_eq!(r.to_bits(), rm::relative_uncertainty(c).to_bits());
        assert_eq!(sd.to_bits(), rm::measured(c).std_dev().to_bits());
        assert_eq!(x, i32::from(rm::is_exact(c)));
        for (f, want) in [
            (
                {
                    let f: TextFunction = rm_constants_unit;
                    f
                },
                rm::unit(c),
            ),
            (rm_constants_name, rm::name(c)),
            (rm_constants_key, rm::key(c)),
        ] {
            let (mut buf, mut needed) = ([1; 256], 0);
            assert_eq!(
                f(i, buf.as_mut_ptr(), buf.len(), &raw mut needed, null_mut()),
                0
            );
            assert_eq!(needed, want.len() + 1);
            assert_eq!(text(&buf), want);
        }
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn earlier_years_fixture_has_the_same_bits_as_rust() {
    let (mut n, mut s) = (0, 0);
    for line in YEARS.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (c, i) = (rm::from_key(f[1]).unwrap(), index(f[1]));
        let year: u16 = f[2].parse().unwrap();
        if f[0] == "value" {
            let (mut v, mut sd, mut x) = (0.0, 0.0, -1);
            assert_eq!(rm_constants_value_in(i, year, &raw mut v, null_mut()), 0);
            assert_eq!(v.to_bits(), rm::value_in(c, year).unwrap().to_bits());
            assert_eq!(
                rm_constants_measured_in(i, year, &raw mut v, &raw mut sd, null_mut()),
                0
            );
            assert_eq!(
                sd.to_bits(),
                rm::measured_in(c, year).unwrap().std_dev().to_bits()
            );
            assert_eq!(rm_constants_is_exact_in(i, year, &raw mut x, null_mut()), 0);
            assert_eq!(x, i32::from(rm::is_exact_in(c, year).unwrap()));
            n += 1;
        } else {
            let from: u16 = f[3].parse().unwrap();
            let mut got = 0.0;
            assert_eq!(
                rm_constants_change_in_sigma(i, from, year, &raw mut got, null_mut()),
                0
            );
            assert_eq!(
                got.to_bits(),
                rm::change_in_sigma(c, from, year).unwrap().to_bits()
            );
            s += 1;
        }
    }
    assert!(n > 480 && s > 300, "{n} {s}");
}

#[test]
fn list_search_years_and_year_agree_with_rust() {
    let mut all = [u32::MAX; 226];
    let mut count = 0;
    assert_eq!(
        rm_constants_list(all.as_mut_ptr(), all.len(), &raw mut count, null_mut()),
        0
    );
    assert_eq!((count, all[225]), (226, 225));
    let mut some = [u32::MAX; 8];
    let t = "neutron";
    assert_eq!(
        rm_constants_search(
            t.as_ptr().cast(),
            t.len(),
            some.as_mut_ptr(),
            some.len(),
            &raw mut count,
            null_mut()
        ),
        0
    );
    let mut want = [rm::Constant::SpeedOfLight; 8];
    assert_eq!(count, rm::search(t, &mut want));
    for i in 0..count {
        assert_eq!(some[i], want[i] as u32);
    }
    let (mut ys, mut year) = ([0u16; 3], 0u16);
    assert_eq!(
        rm_constants_years(ys.as_mut_ptr(), 3, &raw mut count, null_mut()),
        0
    );
    assert_eq!((&ys[..], count), (rm::years(), 3));
    assert_eq!(rm_constants_codata_year(&raw mut year, null_mut()), 0);
    assert_eq!(year, rm::codata_year());
}

#[test]
fn null_pointers_give_status_4_detail_and_no_output() {
    let mut d = detail();
    let mut v = 7.0;
    assert_eq!(
        rm_constants_value(0, null_mut(), &raw mut d),
        RM_CONSTANTS_NULL_POINTER
    );
    assert_eq!(
        (d.kind, text(&d.argument).as_str()),
        (RM_CONSTANTS_NULL_POINTER, "out")
    );
    assert_eq!(
        rm_constants_measured(0, &raw mut v, null_mut(), &raw mut d),
        RM_CONSTANTS_NULL_POINTER
    );
    assert_eq!((v, text(&d.argument).as_str()), (7.0, "std_dev"));
    assert_eq!(rm_constants_planck(null_mut(), &raw mut d), 4);
    assert_eq!(rm_constants_planck_u(&raw mut v, null_mut(), &raw mut d), 4);
    assert_eq!(v, 7.0);
    let mut idx = 99u32;
    assert_eq!(rm_constants_find(null(), 3, &raw mut idx, &raw mut d), 4);
    assert_eq!(
        rm_constants_find("c".as_ptr().cast(), 1, null_mut(), &raw mut d),
        4
    );
    assert_eq!(idx, 99);
    let mut needed = 5usize;
    assert_eq!(
        rm_constants_name(0, null_mut(), 10, &raw mut needed, &raw mut d),
        4
    );
    assert_eq!(needed, 5);
    assert_eq!(
        rm_constants_years(null_mut(), 3, &raw mut needed, null_mut()),
        4
    );
    assert_eq!(
        rm_constants_list(null_mut(), 1, &raw mut needed, null_mut()),
        4
    );
    assert_eq!(needed, 5);
    // A null detail is allowed.
    assert_eq!(rm_constants_value(0, null_mut(), null_mut()), 4);
}

#[test]
fn input_that_rust_rejects_gives_status_1_detail_and_no_output() {
    let mut d = detail();
    let (mut v, mut sd, mut x) = (7.0, 8.0, 9);
    assert_eq!(
        rm_constants_value(226, &raw mut v, &raw mut d),
        RM_CONSTANTS_INVALID_INPUT
    );
    assert_eq!((v, text(&d.argument).as_str()), (7.0, "c"));
    assert_eq!(rm_constants_value(u32::MAX, &raw mut v, &raw mut d), 1);
    assert_eq!(rm_constants_value_in(0, 2018, &raw mut v, &raw mut d), 1);
    assert_eq!(text(&d.argument), "year");
    assert!(!text(&d.reason).is_empty());
    assert_eq!(
        rm_constants_measured_in(0, 2018, &raw mut v, &raw mut sd, &raw mut d),
        1
    );
    assert_eq!(rm_constants_is_exact_in(0, 2018, &raw mut x, &raw mut d), 1);
    assert_eq!((v, sd, x), (7.0, 8.0, 9));
    assert_eq!(
        rm_constants_change_in_sigma(index("planck"), 2022, 2014, &raw mut v, &raw mut d),
        1
    );
    assert_eq!((text(&d.argument).as_str(), v), ("from_year", 7.0));
    assert_eq!(
        rm_constants_change_in_sigma(index("planck"), 2014, 2018, &raw mut v, &raw mut d),
        1
    );
    assert_eq!(text(&d.argument), "to_year");
    let mut i = 99u32;
    let bad = "no such constant";
    assert_eq!(
        rm_constants_find(bad.as_ptr().cast(), bad.len(), &mut i, &raw mut d),
        1
    );
    assert_eq!(
        rm_constants_from_key("Planck".as_ptr().cast(), 6, &mut i, &raw mut d),
        1
    );
    assert_eq!(
        rm_constants_find([0xffu8, 0xfe].as_ptr().cast(), 2, &mut i, &raw mut d),
        1
    );
    assert_eq!(
        (i, text(&d.reason).as_str()),
        (99, "the text is not valid UTF-8")
    );
    // A year with a constant that the year lacks.
    assert_eq!(
        rm_constants_value_in(index("mu_0_over_4pi_1e7"), 2014, &raw mut v, &raw mut d),
        1
    );
    assert_eq!((text(&d.argument).as_str(), v), ("c", 7.0));
}

#[test]
fn a_small_buffer_gives_status_2_and_the_needed_size() {
    let mut d = detail();
    let i = index("speed_of_light");
    let (mut buf, mut needed) = ([9 as c_char; 4], 0usize);
    assert_eq!(
        rm_constants_key(i, buf.as_mut_ptr(), buf.len(), &raw mut needed, &raw mut d),
        RM_CONSTANTS_LENGTH
    );
    assert_eq!((needed, buf), ("speed_of_light".len() + 1, [9; 4]));
    assert_eq!(text(&d.argument), "buf_len");
    // The exact size fits.
    let mut exact = vec![0 as c_char; needed];
    assert_eq!(
        rm_constants_key(i, exact.as_mut_ptr(), needed, &raw mut needed, null_mut()),
        0
    );
    assert_eq!(text(&exact), "speed_of_light");
    let mut small = [5u32; 3];
    let mut count = 0;
    assert_eq!(
        rm_constants_list(small.as_mut_ptr(), 3, &raw mut count, &raw mut d),
        RM_CONSTANTS_LENGTH
    );
    assert_eq!((small, count), ([5; 3], 226));
    let mut ys = [5u16; 2];
    assert_eq!(
        rm_constants_years(ys.as_mut_ptr(), 2, &raw mut count, &raw mut d),
        2
    );
    assert_eq!((ys, count), ([5, 5], 3));
    // Search stops when the array is full.
    let mut two = [0u32; 2];
    assert_eq!(
        rm_constants_search(null(), 0, two.as_mut_ptr(), 2, &raw mut count, null_mut()),
        0
    );
    assert_eq!(count, 2);
}

#[test]
fn four_threads_give_the_same_results() {
    let want: Vec<u64> = rm::list().map(|c| rm::value(c).to_bits()).collect();
    std::thread::scope(|s| {
        for t in 0..4u32 {
            let want = &want;
            s.spawn(move || {
                for round in 0..200 {
                    for i in 0..226u32 {
                        let i = (i + t * 50 + round) % 226;
                        let (mut v, mut sd, mut d) = (0.0, 0.0, detail());
                        assert_eq!(
                            rm_constants_measured(i, &raw mut v, &raw mut sd, &raw mut d),
                            0
                        );
                        assert_eq!(v.to_bits(), want[i as usize]);
                        assert_eq!(rm_constants_value(1000 + i, &raw mut v, &raw mut d), 1);
                        assert_eq!(text(&d.argument), "c");
                    }
                }
            });
        }
    });
}
