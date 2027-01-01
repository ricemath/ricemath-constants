//! The npm workflow and gate must refer to the package builder shipped in the checkout.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn npm_gate_part_runs_from_the_root_when_sourced_by_sh() {
    // Given the gate's root directory and script name, when sh sources the npm part,
    // then the builder and package test run from that root and later steps continue.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("npm gate check skipped: tools is absent from this crate archive");
        return;
    }
    let part = fs::read_to_string(root.join("tools/gate.d/56-npm-package.sh"))
        .expect("npm gate part");
    let dir = std::env::temp_dir().join(format!("npm-gate-part-{}", std::process::id()));
    fs::create_dir_all(dir.join("tools/gate.d")).expect("gate folder");
    fs::create_dir_all(dir.join("wasm")).expect("wasm folder");
    fs::write(dir.join("tools/gate.d/56-npm-package.sh"), part).expect("gate part");
    fs::write(dir.join("wasm/build-npm.sh"), "").expect("builder marker");
    let output = Command::new("sh")
        .args([
            "-c",
            r#"set -eu
bash() { test "$*" = 'wasm/build-npm.sh' && test -f "$1"; }
nice() { test "$PWD" = "$NPM_TEST_ROOT"; }
node() {
    test "$*" = '--test wasm/js/test/package.mjs'
    test "$RICEMATH_CONSTANTS_RESULTS" = "$NPM_TEST_ROOT/target/npm-rust-results.tsv"
    test -f "$RICEMATH_CONSTANTS_RESULTS"
    echo npm-package-checked
}
. ./tools/gate.d/56-npm-package.sh
echo later-gate-steps
"#,
            "tools/gate.sh",
        ])
        .current_dir(&dir)
        .env("NPM_TEST_ROOT", &dir)
        .output()
        .expect("source npm gate part with sh");
    fs::remove_dir_all(&dir).expect("remove temporary gate checkout");
    assert!(
        output.status.success(),
        "npm gate part failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("gate output"),
        "npm-package-checked\nlater-gate-steps\n"
    );
}

#[test]
fn npm_workflow_and_gate_have_their_package_builder() {
    // Given a repository checkout, when npm validation or publishing builds the package,
    // then both callers use the existing offline builder and its actual Wasm crate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in [".github", "tools", "wasm"] {
        if !root.join(folder).is_dir() {
            eprintln!("npm builder check skipped: {folder} is absent from this crate archive");
            return;
        }
    }
    let read = |name: &str| fs::read_to_string(root.join(name)).expect(name);
    let builder = read("wasm/build-npm.sh");
    assert!(builder.starts_with("#!/usr/bin/env bash\n"));
    assert!(builder.contains("set -euo pipefail"));
    assert!(builder.contains("nice -n 10 cargo build --offline --locked -j 2 --release"));
    assert!(builder.contains("--target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml"));
    assert!(builder.contains(
        "cp target/wasm32-unknown-unknown/release/ricemath_constants_wasm.wasm wasm/js/constants.wasm"
    ));
    assert!(builder.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
    let workflow = read(".github/workflows/npm.yml");
    assert_eq!(workflow.matches("bash wasm/build-npm.sh").count(), 2);
    let gate = read("tools/gate.d/56-npm-package.sh");
    assert!(gate.contains("bash wasm/build-npm.sh"));
    assert!(gate.contains("node --test wasm/js/test/package.mjs"));
    for name in ["wasm/Cargo.toml", "wasm/js/test/package.mjs"] {
        assert!(
            root.join(name).is_file(),
            "npm builder input missing: {name}"
        );
    }
}
