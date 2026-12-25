//! Coverage of the Rust functions by the Ada library, and the gate step of `ada/`.
//! The fixture replay itself is the Ada program `ada/tests/src/replay.adb`, run by
//! `tools/ada_gate.sh`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Names of the public functions at the top level of the source files of the crate.
fn rust_functions() -> Vec<String> {
    let mut names = Vec::new();
    for file in ["lib", "lookup", "years", "named"] {
        for line in read(&format!("src/{file}.rs")).lines() {
            if let Some(rest) = line
                .strip_prefix("pub fn ")
                .or(line.strip_prefix("pub const fn "))
            {
                names.push(rest.split(['(', '<']).next().expect("name").to_string());
            }
        }
    }
    names
}

/// Names that the page ada/README.md explains: lines `- absent: `name` reason`.
fn explained(page: &str) -> Vec<String> {
    page.lines()
        .filter_map(|l| l.strip_prefix("- absent: `"))
        .filter_map(|r| r.split('`').next())
        .map(str::to_string)
        .collect()
}

/// The functions that the Ada sources lack and the page does not explain.
fn uncovered(functions: &[String], ada: &str, page: &str) -> Vec<String> {
    let ada = ada.to_lowercase();
    let reasons = explained(page);
    functions
        .iter()
        .filter(|f| !ada.contains(&format!("function {f} ")) && !reasons.contains(f))
        .cloned()
        .collect()
}

fn ada_sources() -> String {
    ["ricemath_constants.ads", "ricemath_constants-named.ads"]
        .iter()
        .map(|f| read(&format!("ada/src/{f}")))
        .collect()
}

#[test]
fn every_public_function_is_covered() {
    let functions = rust_functions();
    assert!(
        functions.len() >= 38,
        "found only {} functions",
        functions.len()
    );
    let missing = uncovered(&functions, &ada_sources(), &read("ada/README.md"));
    assert!(
        missing.is_empty(),
        "not in the Ada library and not on ada/README.md: {missing:?}"
    );
}

#[test]
fn missing_function_fails_the_test_and_names_it() {
    let mut functions = rust_functions();
    functions.push("no_such_function".to_string());
    let missing = uncovered(&functions, &ada_sources(), &read("ada/README.md"));
    assert_eq!(missing, ["no_such_function"]);
    // With a reason on the page the function is allowed.
    let page = "- absent: `no_such_function` the reason\n";
    let left = uncovered(&functions, &ada_sources(), page);
    assert!(left.is_empty(), "{left:?}");
    assert!(gate.trim_end().ends_with("GATE GREEN\\n'"));

#[test]
fn gate_runs_the_ada_step_before_the_last_line() {
    let gate = read("tools/gate.sh");
    let step = gate
        .find("sh tools/ada_gate.sh")
        .expect("ada step in the gate");
    assert!(step < gate.rfind("GATE GREEN").expect("last line"));
    assert!(gate.trim_end().ends_with("GATE GREEN\n'") || gate.trim_end().ends_with("GATE GREEN"));
    let script = read("tools/ada_gate.sh");
    assert!(script.contains("gprbuild -P ada/ricemath_constants.gpr"));
    assert!(script.contains("target/ada/tests/replay"));
}

#[test]
fn missing_tool_stops_the_step_and_names_it() {
    let out = Command::new("/bin/sh")
        .args(["tools/ada_gate.sh", "--check-tools"])
        .env("PATH", "/nonexistent")
        .current_dir(root())
        .output()
        .expect("start sh");
    assert!(!out.status.success(), "the step did not stop");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("gprbuild"), "{err}");
}
