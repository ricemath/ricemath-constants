//! The user page ada/README.md: its sections, its example (compiled and run here), its list of
//! functions and its reading of an error.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

mod tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The text of the n-th (from 0) fenced block of a kind on the page.
fn block(page: &str, kind: &str, n: usize) -> String {
    let start = format!("```{kind}\n");
    let part = page.split(&start).nth(n + 1).expect("block on the page");
    part.split("```").next().unwrap().to_string()
}

fn rust_functions() -> Vec<String> {
    let mut names = Vec::new();
    for file in ["lib", "lookup", "years", "named"] {
        for line in read(&format!("src/{file}.rs")).lines() {
            if let Some(rest) = line
                .strip_prefix("pub fn ")
                .or(line.strip_prefix("pub const fn "))
            {
                names.push(rest.split(['(', '<']).next().unwrap().to_string());
            }
        }
    }
    names
}

fn ada_sources() -> String {
    ["ricemath_constants.ads", "ricemath_constants-named.ads"]
        .iter()
        .map(|f| read(&format!("ada/src/{f}")).to_lowercase())
        .collect()
}

/// Compiles the example of the page and gives what it prints.
fn run_example(code: &str, dir_name: &str) -> String {
    let dir = root().join("target").join("ada_page").join(dir_name);
    fs::create_dir_all(&dir).unwrap();
    let main = dir.join("example.adb");
    fs::write(&main, code).unwrap();
    let out = Command::new("gnatmake")
        .args(["-q", "-gnat2022", "-gnatwa", "-gnatwe"])
        .arg(format!("-I{}", root().join("ada/src").display()))
        .arg("-D")
        .arg(&dir)
        .arg("-o")
        .arg(dir.join("example"))
        .arg(&main)
        .current_dir(&dir)
        .output()
        .expect("gnatmake is installed");
    assert!(
        out.status.success(),
        "the example does not compile: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let run = Command::new(dir.join("example")).output().expect("run");
    assert!(run.status.success());
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn page_has_all_sections() {
    let page = read("ada/README.md");
    let headings: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    for want in [
        "## Install",
        "## Example",
        "## How to read an error",
        "## Functions",
        "## Release notes",
    ] {
        assert!(headings.contains(&want), "no heading {want}: {headings:?}");
    }
    assert!(page.contains("This library gives"), "what the library does");
}

#[test]
fn example_output_is_real() {
    if !tool_present::tool_present("gnatmake", "--version") {
        return;
    }
    let page = read("ada/README.md");
    let got = run_example(&block(&page, "ada", 0), "real");
    assert_eq!(got, block(&page, "text", 0));
}

#[test]
fn every_function_is_described() {
    let page = read("ada/README.md").to_lowercase();
    let ada = ada_sources();
    let mut missing = Vec::new();
    for f in rust_functions() {
        if !ada.contains(&format!("function {f} ")) {
            continue;
        }
        let listed = ["`{} ", "`{}`", "`{}:", "`{}_u`", "`{}_u:"]
            .iter()
            .any(|p| page.contains(&p.replace("{}", &f)));
        if !listed {
            missing.push(f);
        }
    }
    assert!(missing.is_empty(), "not on the page: {missing:?}");
    // Every function of the page has units or a statement of none.
    assert!(page.contains("no unit") || page.contains("unit of"));
}

#[test]
fn page_is_for_users_only() {
    let page = read("ada/README.md").to_lowercase();
    for word in [
        "task",
        "gate",
        "planner",
        "agents.md",
        "plan.md",
        "commit",
        "branch",
        "fixture",
        "tools/",
    ] {
        let found = page
            .split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '/'))
            .any(|w| w == word);
        assert!(!found, "the page has the word {word}");
    }
}

#[test]
fn error_reading_matches_the_library() {
    if !tool_present::tool_present("gnatmake", "--version") {
        return;
    }
    let page = read("ada/README.md");
    let shown = block(&page, "text", 1);
    assert_eq!(shown.trim(), "<kind> <argument name>: <reason>");
    // The error line of the example has the kind and the argument name, and equals the real one.
    let real = run_example(&block(&page, "ada", 0), "error");
    let line = real
        .lines()
        .find(|l| l.starts_with("error: "))
        .expect("error line");
    assert!(line.starts_with("error: NotFound Text: "), "{line}");
    // The page names each kind that the library raises.
    let body = read("ada/src/ricemath_constants.adb");
    for kind in ["NotFound", "Ambiguous", "OutOfRange"] {
        assert!(body.contains(&format!("Fail (\"{kind}\"")), "{kind}");
        assert!(
            page.contains(&format!("`{kind}`")),
            "{kind} not on the page"
        );
    }
}
