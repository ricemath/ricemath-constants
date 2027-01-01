//! The uncertainty marks for the functions covered by this task are resolved.
#![cfg(test)]

use std::fs;
use std::path::Path;

const FUNCTIONS: &[(&str, &str)] = &[("years", "change_in_sigma")];

#[test]
fn named_functions_have_no_open_uncertainty_marks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        eprintln!("number-form lists are absent in the unpacked package; skipping marks check");
        return;
    }

    for &(module, name) in FUNCTIONS {
        let text = fs::read_to_string(lists.join(format!("{module}.tsv")))
            .unwrap_or_else(|error| panic!("{module}::{name}: cannot read list: {error}"));
        let mut lines = text.lines();
        let header = lines.next().expect("number-form list has a header");
        let reason = header
            .split('\t')
            .position(|column| column == "reason")
            .unwrap_or_else(|| panic!("{module}::{name}: reason column is absent"));
        let row = lines
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: function row is absent"));
        let reason = row
            .split('\t')
            .nth(reason)
            .unwrap_or_else(|| panic!("{module}::{name}: reason cell is absent"));
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: unresolved reason: {reason}"
        );
    }
}
