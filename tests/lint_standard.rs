//! Lint standard v1: the check passes on the repository and fails on an `allow` attribute.

use std::path::Path;
use std::process::Command;

const CHECK: &str = "tools/lint/check_lints.py";

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn check_passes_on_the_repository() {
    let run = Command::new("python3")
        .arg("-I")
        .arg(root().join(CHECK))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn check_fails_and_names_a_file_with_allow() {
    let dir = std::env::temp_dir().join(format!("lint_standard_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("tools/lint")).unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::copy(root().join(CHECK), dir.join(CHECK)).unwrap();
    std::fs::write(dir.join("src/lib.rs"), "#![forbid(unsafe_code)]\n").unwrap();
    std::fs::write(
        dir.join("src/bad.rs"),
        concat!("#[al", "low(dead_code)]\nfn f() {}\n"),
    )
    .unwrap();
    let run = Command::new("python3")
        .arg("-I")
        .arg(dir.join(CHECK))
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("src/bad.rs"));
}
