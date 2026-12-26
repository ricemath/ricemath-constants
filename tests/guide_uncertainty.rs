//! The examples of docs/guide/numbers-with-an-uncertainty.md. Each function is the code of one
//! example; its output must be the text block that follows the code on the page.

use ricemath_constants::*;
use core::fmt::Write;

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

fn output_block(n: usize) -> String {
    let block = PAGE
        .split("```text\n")
        .skip(1)
        .nth(n)
        .expect("output block");
    block.split("```").next().unwrap().to_string()
}

#[test]
fn plain_call() {
    let mut o = String::new();
    writeln!(o, "{:e}", value(Constant::FineStructureConstant)).unwrap();
    assert_eq!(o, output_block(0));
}

#[test]
fn side_by_side() {
    let mut o = String::new();
    for c in [Constant::FineStructureConstant, Constant::SpeedOfLight] {
        let m = measured(c);
        writeln!(o, "plain: {:e}", value(c)).unwrap();
        writeln!(o, "uncertain: {:e} +/- {:e}", m.value(), m.std_dev()).unwrap();
    }
    assert_eq!(o, output_block(1));
}

#[test]
fn exact_flags() {
    let mut o = String::new();
    writeln!(o, "{}", is_exact(Constant::SpeedOfLight)).unwrap();
    writeln!(o, "{}", is_exact(Constant::FineStructureConstant)).unwrap();
    assert_eq!(o, output_block(2));
}

#[test]
fn warning_and_unavailable() {
    let r = Uncertain {
        value: 1.5,
        std_dev: 0.25,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "x",
        }),
    };
    let mut o = String::new();
    writeln!(o, "{r}").unwrap();
    writeln!(
        o,
        "{}",
        Unavailable {
            reason: "slope is zero"
        }
    )
    .unwrap();
    assert_eq!(o, output_block(3));
}

#[test]
fn bad_correlation() {
    let mut o = String::new();
    writeln!(
        o,
        "{}",
        UncertainError::BadCorrelation {
            reason: "is not symmetric"
        }
    )
    .unwrap();
    assert_eq!(o, output_block(4));
}

#[test]
fn exact_list_is_true() {
    for c in [
        Constant::SpeedOfLight,
        Constant::Planck,
        Constant::ElementaryCharge,
        Constant::BoltzmannConstant,
        Constant::AvogadroConstant,
    ] {
        assert!(is_exact(c));
    }
}
