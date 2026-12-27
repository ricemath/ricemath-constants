//! The platform workflow tests the unpacked crate package in the native, Alpine and emulated jobs.
#![cfg(test)]

use std::path::Path;

fn workflow() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/platform-tests.yml");
    std::fs::read_to_string(&path).unwrap_or_default()
}

/// Text of one job: from `  <name>:` to the next job at the same indent.
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let Some(start) = text.find(&head) else {
        return String::new();
    };
    let rest = &text[start + 1..];
    let body = &rest[head.len() - 1..];
    let end = body
        .match_indices("\n  ")
        .find(|(i, _)| body[i + 3..].chars().next().is_some_and(|c| c != ' '))
        .map_or(rest.len(), |(i, _)| i + head.len() - 1);
    rest[..end].to_owned()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(!body.is_empty(), "job {name} not found");
        assert!(
            body.contains("cargo package --no-verify --allow-dirty"),
            "{name}: no cargo package"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("package-test"),
            "{name}: no package-test target dir"
        );
    }
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    let body = job(&workflow(), "native");
    assert!(body.contains("cygpath -u"));
}

#[test]
fn emulated_job_uses_cross_in_the_unpacked_folder() {
    let body = job(&workflow(), "emulated");
    assert!(body.contains("CROSS_CONFIG"));
    assert!(body.contains("cross test --release --target"));
    let cross = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/cross.toml"),
    )
    .unwrap_or_default();
    for t in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        assert!(
            cross.contains(&format!("[target.{t}]\nrunner = \"native\"")),
            "{t}"
        );
    }
}
