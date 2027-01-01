//! Native Blood package acceptance checks; compilation stays in the Blood gate step.
use std::{fs, path::Path};

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("package source exists")
}

#[test]
fn workspace_manifests() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let workspace = read("blood/workspace.blood");
    assert!(workspace.contains("members: [\"constants\", \"check\", \"example\", \"bench\"]"));
    let bench = read("blood/bench/package.blood");
    assert!(bench.contains("name: \"bench\""));
    assert!(bench.contains("deps: [Dep { name: \"ricemath_constants\" }]"));
    assert!(bench.contains("caps: []") && !bench.contains("ffi") && !bench.contains("entry"));
    assert!(!read("blood/bench/main.blood").contains("extern"));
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

#[test]
fn first_four_modules() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    for year in [2010, 2014] {
        let rust = read(&format!("src/table_{year}.rs"));
        let blood = read(&format!("blood/constants/table_{year}.blood"));
        let rows = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|line| line.trim_start().starts_with("(\""))
                .map(|line| line.trim().to_owned())
                .collect()
        };
        assert_ne!(rows(&rust).len(), 0);
        assert_eq!(rows(&rust), rows(&blood));
    }
    let rust = read("src/table_2022.rs");
    let blood = read("blood/constants/table_2022.blood");
    let rows = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| line.trim_start().starts_with("Entry { key:"))
            .map(|line| line.trim().to_owned())
            .collect()
    };
    assert_ne!(rows(&rust).len(), 0);
    assert_eq!(rows(&rust), rows(&blood));
    let library = read("blood/constants/lib.blood");
    for signature in [
        "value(c: Constant) -> f64",
        "uncertainty(c: Constant) -> f64",
        "relative_uncertainty(c: Constant) -> f64",
        "unit(c: Constant) -> str",
        "is_exact(c: Constant) -> bool",
        "measured(c: Constant) -> Measured",
        "name(c: Constant) -> str",
        "key(c: Constant) -> str",
    ] {
        assert!(library.contains(&format!("pub fn {signature}")));
    }
    let errors = read("blood/constants/error.blood");
    assert!(errors.contains("NotFinite { input: str }"));
    assert!(errors.contains("OutOfRange { input: str, rule: str }"));
}

fn blood_files(folder: &Path) -> Vec<std::path::PathBuf> {
    fs::read_dir(folder)
        .expect("source folder exists")
        .map(|entry| entry.expect("directory entry is readable").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "blood"))
        .collect()
}

#[test]
fn native_package_isolation() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for folder in ["blood", "blood/constants", "blood/check"] {
        for path in blood_files(&root.join(folder)) {
            let text = fs::read_to_string(&path).expect("Blood source is readable");
            for line in text
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
            {
                assert!(!line.split_whitespace().any(|word| word == "extern"));
                assert!(!line.contains("ffi:"));
                if folder == "blood/constants" && !path.ends_with("package.blood") {
                    assert!(text.starts_with("namespace ricemath_constants\n"));
                    for function in [
                        "exp", "exp2", "expm1", "ln", "log1p", "log2", "log10", "pow", "sin",
                        "cos", "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh",
                        "tanh", "cbrt", "hypot", "erf", "erfc",
                    ] {
                        assert!(!line.contains(&format!(".{function}(")));
                    }
                    assert!(!line.contains("_ratio(") && !line.contains("_i64("));
                    assert!(
                        path.ends_with("named.blood")
                            || path.ends_with("named_tests.blood")
                            || (!line.contains("_u(") && !line.contains("_propagate("))
                    );
                    if !path.to_string_lossy().ends_with("_tests.blood") {
                        assert!(!line.contains("std.sys."));
                    }
                }
            }
        }
    }
}

#[test]
fn native_unit_coverage() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let tests = read("blood/constants/lib_tests.blood");
    assert!(tests.contains("all eight accessors match every Rust table row"));
    assert!(tests.contains("measured and relative uncertainty Rust edges"));
    let errors = read("blood/constants/error_tests.blood");
    assert!(errors.contains("rejects every Rust invalid standard deviation"));
    assert!(errors.contains("constructor accepts Rust zero and unchecked value edges"));
    for file in [
        "lib_tests",
        "error_tests",
        "table_2010_tests",
        "table_2014_tests",
        "table_2022_tests",
    ] {
        let source = read(&format!("blood/constants/{file}.blood"));
        assert!(!source.contains("@skip") && !source.contains("@target"));
    }
}

#[test]
fn compiler_fault_record() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let text = read("blood/COMPILER-BUGS.md");
    assert!(text.starts_with("# Blood compiler fault records\n"));
    assert!(!text.contains("<!-- user-page -->"));
    for part in [
        "reproducer",
        "package.blood",
        "commands",
        "blood --version",
        "Operating system",
        "architecture",
        "Expected output",
        "actual output",
        "full messages",
        "Workaround",
        "attempts",
        "sizes",
    ] {
        assert!(text.contains(part), "{part}");
    }
}

#[test]
fn standing_safeguards() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    // Given this native port, its gate runs only local, bounded package checks.
    let gate = read("tools/gate.d/75-blood.sh");
    assert!(gate.contains("ulimit -v 8388608"));
    assert!(gate.contains("BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10"));
    assert!(gate.contains("ignore_patterns(\".blood\")"));
    assert!(!gate.contains("curl ") && !gate.contains("ssh "));
    assert!(!gate.contains("git push") && !gate.contains("tools/gate.sh"));
}

#[test]
fn gate_enforces_fresh_counts_and_replay() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let gate = read("tools/gate.d/75-blood.sh");
    for required in [
        "tools/blood_gate.py",
        "--counts",
        "blood/check/replay.py",
        "target/blood/table.tsv",
        "blood_table",
        "blood build check.main",
    ] {
        assert!(
            gate.contains(required),
            "missing gate requirement: {required}"
        );
    }
    assert_eq!(gate.matches("blood test").count(), 1);
}

#[test]
fn blood_gate_placement() {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("blood").is_dir() {
        eprintln!("skipped: blood/ is not in this package");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = read("tools/gate.sh");
    let language = gate
        .find("step \"Visual Basic:")
        .expect("last built-in language step");
    let parts = gate
        .find("for part in tools/gate.d/")
        .expect("parts runner");
    let pages = gate
        .rfind("step \"Made files: check of the pages")
        .expect("final page check");
    assert!(language < parts && parts < pages);
    let mut names: Vec<_> = fs::read_dir(root.join("tools/gate.d"))
        .expect("gate parts exist")
        .map(|entry| entry.expect("readable gate part").path())
        .collect();
    names.sort();
    let mut blood = 0;
    for path in names {
        let text = fs::read_to_string(&path).expect("gate part is readable");
        if text.lines().any(|line| line.starts_with("step \"Blood")) {
            blood += 1;
        }
        if text
            .lines()
            .any(|line| line.starts_with("step \"Java:") || line.starts_with("step \"C#:"))
        {
            assert!(path.file_name().expect("part name") < std::ffi::OsStr::new("75-blood.sh"));
        }
    }
    assert_eq!(blood, 1);
    let scope = read("tools/gate_scope.py");
    assert!(scope.contains("\"blood\": (r\"Blood\", (\"blood/\",), (\"blood\",)),"));
}

#[test]
fn bench_coverage_and_baseline_page() {
    let bench = read("blood/bench/main.blood");
    let count = bench.matches("pub fn bench_").count();
    assert!((1..=40).contains(&count));
    assert_eq!(
        count,
        bench.matches("(mut b: std.perf.Bencher) -> u64").count()
    );
    let page = read("blood/PERFORMANCE.md");
    assert!(!page.contains("<!-- user-page -->"));
    for word in [
        "blood bench --save before",
        "blood bench --compare before",
        "Omitted",
        "Operating system",
        "Architecture",
        "Compiler",
    ] {
        assert!(page.contains(word), "missing {word}");
    }
    let gate = read("tools/gate.d/75-blood.sh");
    assert!(gate.contains("blood check") && !gate.contains("blood bench"));
}
