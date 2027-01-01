//! Native Blood package acceptance checks; compilation stays in the Blood gate step.
use std::{fs, path::Path};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("package source exists")
}

#[test]
fn workspace_manifests() {
    let workspace = read("blood/workspace.blood");
    assert!(workspace.contains("members: [\"constants\", \"check\"]"));
    assert!(workspace.contains("toolchain: \"0.0.25\""));
    let library = read("blood/constants/package.blood");
    assert!(library.contains("name: \"ricemath_constants\""));
    assert!(library.contains("version: \"0.1.0\""));
    assert!(library.contains("caps: []"));
    assert!(!library.contains("deps:") && !library.contains("ffi"));
    let check = read("blood/check/package.blood");
    assert!(check.contains("entry: \"check.main\""));
    assert!(check.contains("Dep { name: \"ricemath_constants\" }"));
    assert!(check.contains("caps: [.Env, .Fs, .Stdio]"));
    let ignore = read(".gitignore");
    assert!(ignore.lines().any(|line| line == "blood/.blood/"));
    assert!(ignore.lines().any(|line| line == "blood/*/.blood/"));
}
