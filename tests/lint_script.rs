//! tools/lint.sh in a temporary git repository with two language folders and a false linter on a small PATH.
//! The unpacked crate has no tools/ folder: then the test prints a message and passes.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SYSTEM_TOOLS: [&str; 15] = [
    "sh", "git", "sort", "cut", "grep", "mktemp", "rm", "dirname", "tr", "touch", "cat", "sed",
    "ls", "tee", "test",
];
const FAKE_LINTERS: [&str; 5] = ["cc", "c++", "gofmt", "go", "golangci-lint"];

fn find_tool(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn run(dir: &Path, args: &[&str], bin: &Path, fail: bool) -> Output {
    let mut command = Command::new(bin.join("sh"));
    command
        .current_dir(dir)
        .env_clear()
        .env("PATH", bin)
        .env("HOME", dir)
        .env("LINT_FAKE_FAIL", if fail { "1" } else { "0" })
        .arg("tools/lint.sh")
        .args(args);
    command.output().expect("run tools/lint.sh")
}

fn git(dir: &Path, bin: &Path, args: &[&str]) {
    let status = Command::new(bin.join("git"))
        .current_dir(dir)
        .env_clear()
        .env("PATH", bin)
        .env("HOME", dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .status()
        .expect("run git");
    assert!(status.success(), "git {args:?} failed");
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn lint_script_selects_and_reports_languages() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint.sh");
    if !root.join("tools").is_dir() {
        println!("lint_script: no tools/ folder in this tree; test skipped");
        return;
    }
    assert!(script.is_file(), "tools/lint.sh is missing");
    let work = std::env::temp_dir().join(format!("lint-script-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let bin = work.join("bin");
    let repo = work.join("repo");
    fs::create_dir_all(&bin).expect("bin folder");
    fs::create_dir_all(repo.join("tools")).expect("tools folder");
    for tool in SYSTEM_TOOLS {
        let found = find_tool(tool).unwrap_or_else(|| panic!("{tool} not found on PATH"));
        symlink(found, bin.join(tool)).expect("link tool");
    }
    let fake = work.join("fake.sh");
    fs::write(
        &fake,
        "#!/bin/sh\n[ \"$LINT_FAKE_FAIL\" = 1 ] && exit 1\nexit 0\n",
    )
    .expect("fake");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("mode");
    for name in FAKE_LINTERS {
        symlink(&fake, bin.join(name)).expect("link fake");
    }
    fs::copy(&script, repo.join("tools/lint.sh")).expect("copy script");
    for folder in ["capi", "go"] {
        fs::create_dir_all(repo.join(folder)).expect("language folder");
    }
    fs::write(repo.join("capi/a.c"), "int a;\n").expect("c file");
    fs::write(repo.join("go/a.go"), "package a\n").expect("go file");
    git(&repo, &bin, &["init", "-q"]);
    git(&repo, &bin, &["add", "-A"]);
    git(&repo, &bin, &["commit", "-q", "-m", "start"]);
    git(
        &repo,
        &bin,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );

    // A clean branch names no language.
    let clean = run(&repo, &[], &bin, false);
    assert!(clean.status.success(), "clean: {}", text(&clean));
    assert!(!text(&clean).contains("lint:"), "clean: {}", text(&clean));

    // A new file that is not in git: only its language.
    fs::write(repo.join("go/b.go"), "package a\n").expect("new file");
    let one = run(&repo, &[], &bin, false);
    assert!(one.status.success(), "one: {}", text(&one));
    assert!(
        text(&one).contains("lint: go is done"),
        "one: {}",
        text(&one)
    );
    assert!(!text(&one).contains("capi"), "one: {}", text(&one));

    // A finding: exit 1 and the language is named.
    let bad = run(&repo, &["capi"], &bin, true);
    assert_eq!(bad.status.code(), Some(1), "bad: {}", text(&bad));
    assert!(
        text(&bad).contains("lint: capi has findings"),
        "bad: {}",
        text(&bad)
    );

    // A tool that is not installed is an error, not a skip.
    fs::remove_file(bin.join("cc")).expect("remove cc");
    let missing = run(&repo, &["capi"], &bin, false);
    assert_eq!(
        missing.status.code(),
        Some(1),
        "missing: {}",
        text(&missing)
    );
    assert!(
        text(&missing).contains("lint: capi has findings"),
        "missing: {}",
        text(&missing)
    );

    let _ = fs::remove_dir_all(&work);
}
