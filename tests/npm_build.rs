//! The npm workflow and gate must refer to the package builder shipped in the checkout.

use std::fs;
use std::path::Path;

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
