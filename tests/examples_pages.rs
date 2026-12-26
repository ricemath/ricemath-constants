//! The three worked examples of docs/pages/examples.md. Each function here is the code of one
//! example; its output must be the text block that follows the code on the page.

use ricemath_constants::*;
use core::fmt::Write;

const PAGE: &str = include_str!("../docs/pages/examples.md");

/// The text of the n-th (from 0) fenced block of the kind `text`.
fn output_block(n: usize) -> String {
    let mut blocks = PAGE.split("```text\n").skip(1);
    let block = blocks.nth(n).expect("the page has this output block");
    block.split("```").next().unwrap().to_string()
}

fn example_one() -> String {
    let alpha = measured(Constant::FineStructureConstant);
    let mut out = String::new();
    writeln!(out, "value: {:e}", alpha.value()).unwrap();
    writeln!(out, "standard uncertainty: {:e}", alpha.std_dev()).unwrap();
    writeln!(out, "unit: {}", unit(Constant::FineStructureConstant)).unwrap();
    writeln!(out, "exact: {}", is_exact(Constant::FineStructureConstant)).unwrap();
    out
}

fn example_two() -> String {
    let mut out = String::new();
    let c = find("h").unwrap();
    writeln!(out, "key: {}", key(c)).unwrap();
    writeln!(out, "name: {}", name(c)).unwrap();
    writeln!(out, "exact in 2014: {:?}", is_exact_in(c, 2014)).unwrap();
    writeln!(out, "exact in 2022: {:?}", is_exact_in(c, 2022)).unwrap();
    writeln!(
        out,
        "no such constant: {:?}",
        find("no such constant").is_err()
    )
    .unwrap();
    out
}

fn example_three() -> String {
    let mut out = String::new();
    let c = Constant::ProtonMass;
    for year in years() {
        writeln!(out, "{year}: {:e}", value_in(c, *year).unwrap()).unwrap();
    }
    let shift = change_in_sigma(c, 2014, 2022).unwrap();
    writeln!(
        out,
        "shift 2014 to 2022 in standard uncertainties: {shift:.3}"
    )
    .unwrap();
    writeln!(out, "year 2018: {}", value_in(c, 2018).unwrap_err()).unwrap();
    out
}

#[test]
fn example_one_agrees_with_the_page() {
    assert_eq!(example_one(), output_block(0));
}

#[test]
fn example_two_agrees_with_the_page() {
    assert_eq!(example_two(), output_block(1));
}

#[test]
fn example_three_agrees_with_the_page() {
    assert_eq!(example_three(), output_block(2));
}
