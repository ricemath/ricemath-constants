//! The Ada package of `ada/`: manifest, sources, generator and build.
//! The tests call `python3`, `gprbuild` and the test program of `ada/tests`; when a tool is
//! not installed the test fails and says so.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("read dir") {
        let p = e.expect("entry").path();
        if p.is_dir() {
            files(&p, out);
        } else {
            out.push(p);
        }
    }
}

fn ada_files() -> Vec<PathBuf> {
    let mut v = Vec::new();
    files(&root().join("ada"), &mut v);
    v
}

fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program)
        .args(args)
        .current_dir(root())
        .output()
        .unwrap_or_else(|e| panic!("the tool `{program}` is not installed or fails to start: {e}"));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{program} {args:?} failed:\n{text}");
    text
}

#[test]
fn manifest_and_no_c_code() {
    let manifest = fs::read_to_string(root().join("ada/alire.toml")).expect("manifest");
    assert!(
        manifest
            .lines()
            .any(|l| l.trim() == "name = \"ricemath_constants\"")
    );
    for p in ada_files() {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        assert!(!matches!(ext, "c" | "h" | "cc" | "cpp"), "C code in {p:?}");
    }
}

#[test]
fn model_epsilon_only() {
    for p in ada_files() {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if matches!(ext, "ads" | "adb") {
            let text = fs::read_to_string(&p).expect("source");
            assert!(!text.contains("Real'Epsilon"), "Real'Epsilon in {p:?}");
        }
    }
}

#[test]
fn generator_output_is_stable() {
    let base = std::env::temp_dir().join(format!("ricemath_ada_gen_{}", std::process::id()));
    let (a, b) = (base.join("a"), base.join("b"));
    fs::create_dir_all(&a).expect("dir a");
    fs::create_dir_all(&b).expect("dir b");
    run(
        "python3",
        &["-I", "tools/gen_ada.py", "--out", a.to_str().expect("path")],
    );
    run(
        "python3",
        &["-I", "tools/gen_ada.py", "--out", b.to_str().expect("path")],
    );
    let mut names: Vec<_> = fs::read_dir(&a)
        .expect("list")
        .map(|e| e.expect("entry").file_name())
        .collect();
    names.sort();
    assert_eq!(names.len(), 5);
    for n in names {
        let first = fs::read(a.join(&n)).expect("a");
        assert_eq!(
            first,
            fs::read(b.join(&n)).expect("b"),
            "{n:?} differs between runs"
        );
        assert_eq!(
            first,
            fs::read(if n.to_string_lossy().starts_with("random_") {
                root().join("ada/tests/src").join(&n)
            } else {
                root().join("ada/src").join(&n)
            })
            .expect("committed"),
            "{n:?} differs from the committed file"
        );
    }
    fs::remove_dir_all(&base).ok();
}

#[test]
fn ada_package_builds_clean_and_passes() {
    // The project file sets -gnatwa -gnatwe: a warning is an error.
    run(
        "gprbuild",
        &["-P", "ada/ricemath_constants.gpr", "-p", "-j2", "-q"],
    );
    run(
        "gprbuild",
        &[
            "-P",
            "ada/tests/ricemath_constants_tests.gpr",
            "-p",
            "-j2",
            "-q",
        ],
    );
    let out = run("target/ada/tests/test_library", &[]);
    assert!(out.contains("checks passed"), "{out}");
}

#[test]
fn each_rust_function_has_an_ada_function() {
    let spec = fs::read_to_string(root().join("ada/src/ricemath_constants.ads")).expect("spec");
    let spec = spec.to_lowercase();
    let lib = fs::read_to_string(root().join("src/lib.rs")).expect("lib.rs")
        + &fs::read_to_string(root().join("src/lookup.rs")).expect("lookup.rs")
        + &fs::read_to_string(root().join("src/years.rs")).expect("years.rs");
    let mut n = 0;
    for line in lib.lines() {
        if let Some(rest) = line
            .strip_prefix("pub fn ")
            .or(line.strip_prefix("pub const fn "))
        {
            let name = rest.split('(').next().expect("name");
            assert!(
                spec.contains(&format!("function {name} ")),
                "no Ada function for {name}"
            );
            n += 1;
        }
    }
    assert!(n >= 18, "found only {n} functions");
    let named =
        fs::read_to_string(root().join("ada/src/ricemath_constants-named.ads")).expect("named");
    assert_eq!(named.matches("function ").count(), 60);
}

#[test]
fn size_limits_hold() {
    // The new files: those of ada/, tools/gen_ada.py and this test.
    let new_files = ada_files().len() + 2;
    assert!(new_files <= 26, "{new_files} new files");
    // The hand-written functions are those of the package specification.
    let spec = fs::read_to_string(root().join("ada/src/ricemath_constants.ads")).expect("spec");
    let functions = spec
        .lines()
        .filter(|l| l.trim_start().starts_with("function "))
        .count();
    assert!(functions <= 30, "{functions} hand-written functions");
}
