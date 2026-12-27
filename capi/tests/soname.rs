//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only the short name.
#![cfg(target_os = "linux")]
#![expect(clippy::unwrap_used, clippy::expect_used, reason = "a test stops with a message when a tool is missing")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_constants_capi.so";

fn target_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR") {
        return PathBuf::from(dir);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("target")
}

fn build_shared_library() -> PathBuf {
    let cargo = env!("CARGO");
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", env!("CARGO_PKG_NAME")])
        .status()
        .expect("cargo runs");
    assert!(status.success(), "cargo build of the C library failed");
    let file = target_dir().join("debug").join(SHORT_NAME);
    assert!(file.is_file(), "missing {}", file.display());
    file
}

fn needed(binary: &Path) -> Vec<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(binary)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf failed");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

fn soname(library: &Path) -> Option<String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(library)
        .output()
        .expect("readelf runs");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1)?.split(']').next().map(str::to_owned))
}

#[test]
fn shared_library_has_the_soname_of_its_short_name() {
    let library = build_shared_library();
    assert_eq!(soname(&library).as_deref(), Some(SHORT_NAME));
}

#[test]
fn program_linked_with_the_full_path_needs_only_the_short_name() {
    let library = build_shared_library();
    let dir = std::env::temp_dir().join(format!("rm-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("main.c");
    std::fs::write(&source, "int main(void) { return 0; }\n").unwrap();
    let binary = dir.join("linked");
    // Given a program that uses no symbol of the library, when it is linked, then --no-as-needed keeps the library in NEEDED.
    let status = Command::new("cc")
        .arg(&source)
        .arg(&library)
        .arg("-Wl,--no-as-needed")
        .arg("-Wl,-rpath,/nonexistent-build-folder")
        .arg("-o")
        .arg(&binary)
        .status()
        .expect("cc runs");
    assert!(status.success(), "linking failed");
    let names = needed(&binary);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(names.iter().any(|n| n == SHORT_NAME), "NEEDED is {names:?}");
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {names:?}"
    );
}
