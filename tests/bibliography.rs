//! Tests of tools/bibliography.py on a small sample (tests/bibliography/sample).
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let t = to.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            fs::copy(e.path(), t).unwrap();
        }
    }
}

fn run(root: &Path, flag: &str) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/bibliography.py", flag, "--root"])
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A written copy of the sample; the name makes the folder unique.
fn sample(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("bib-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy_dir(Path::new("tests/bibliography/sample"), &root);
    assert!(run(&root, "--write").0);
    root
}

fn edit(root: &Path, file: &str, from: &str, to: &str) {
    let p = root.join(file);
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains(from), "{from} not in {file}");
    fs::write(p, text.replace(from, to)).unwrap();
}

fn fails_with(name: &str, file: &str, from: &str, to: &str, expect: &str) {
    let root = sample(name);
    let (ok, out) = run(&root, "--check");
    assert!(ok, "sample must pass first: {out}");
    edit(&root, file, from, to);
    let (ok, out) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(!ok, "check must fail: {out}");
    assert!(out.contains(expect), "expected `{expect}` in: {out}");
}

#[test]
fn sample_passes() {
    let root = sample("pass");
    let (ok, out) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(ok, "{out}");
}

#[test]
fn new_public_function_without_entry_fails_and_names_it() {
    fails_with(
        "new",
        "src/lib.rs",
        "pub fn beta",
        "pub fn gamma",
        "gamma: no entry",
    );
}

#[test]
fn gap_not_in_first_gaps_fails() {
    fails_with(
        "first",
        "docs/bibliography/first-gaps.txt",
        "beta",
        "",
        "beta: not in docs/bibliography/first-gaps.txt",
    );
}

#[test]
fn incomplete_function_must_be_in_gap_list() {
    fails_with(
        "gap",
        "docs/missing-citations.txt",
        "beta",
        "other",
        "beta: not complete",
    );
}

#[test]
fn complete_function_in_gap_list_fails() {
    fails_with(
        "done",
        "docs/bibliography/functions.toml",
        "locator = \"missing\", read = \"none\"",
        "locator = \"p. 1\", read = \"direct\"",
        "beta: complete, but in docs/missing-citations.txt",
    );
}

#[test]
fn name_missing_from_src_fails() {
    fails_with(
        "src",
        "src/lib.rs",
        "pub fn alpha",
        "fn alpha",
        "alpha: no such function in src/",
    );
}

#[test]
fn ref_to_unknown_work_fails() {
    fails_with(
        "work",
        "docs/bibliography/functions.toml",
        "work = \"smith2000\", locator = \"eq. 1\"",
        "work = \"jones1999\", locator = \"eq. 1\"",
        "not in works.toml",
    );
}

#[test]
fn missing_via_fails() {
    fails_with(
        "via",
        "docs/bibliography/functions.toml",
        "read = \"direct\"",
        "read = \"via\"",
        "needs `via`",
    );
}

#[test]
fn missing_heading_fails() {
    fails_with(
        "head",
        "docs/methods/lib.md",
        "## alpha",
        "## other",
        "heading missing",
    );
}

#[test]
fn direct_ref_without_locator_fails() {
    fails_with(
        "loc",
        "docs/bibliography/functions.toml",
        "locator = \"eq. 1\"",
        "locator = \"missing\"",
        "needs a locator",
    );
}

#[test]
fn stale_written_file_fails() {
    fails_with(
        "stale",
        "src/lib.rs",
        "/// # References",
        "/// # Changed",
        "differs from what --write gives",
    );
}

#[test]
fn made_files_are_written_and_not_compared() {
    let root = sample("made");
    fs::write(root.join("docs/pages/bibliography.md"), "old\n").unwrap();
    fs::remove_file(root.join("docs/bibliography/works.bib")).unwrap();
    let (ok, out) = run(&root, "--check");
    let page = fs::read_to_string(root.join("docs/pages/bibliography.md")).unwrap();
    let bib = root.join("docs/bibliography/works.bib").is_file();
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let _ = fs::remove_dir_all(&root);
    assert!(ok && bib && page.contains("# Bibliography"), "{out}");
    assert!(!readme.contains("Sources:"), "{readme}");
}

#[test]
fn spec_read_above_register_fails() {
    let root = sample("spec");
    fs::create_dir_all(root.join("spec")).unwrap();
    // beta has read none for smith2000 only in its own ref; alpha reads it directly, so `direct` is allowed.
    fs::write(
        root.join("spec/a.yaml"),
        "name: x\nwork: smith2000\nread: direct\n",
    )
    .unwrap();
    assert!(run(&root, "--check").0);
    fs::write(
        root.join("spec/a.yaml"),
        "name: x\nwork: nobody\nread: direct\n",
    )
    .unwrap();
    let (ok, out) = run(&root, "--check");
    let _ = fs::remove_dir_all(&root);
    assert!(!ok && out.contains("not in works.toml"), "{out}");
}
