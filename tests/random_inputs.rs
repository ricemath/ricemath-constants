//! Random C input checker contracts, exercised without Python test dependencies.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn checkout() -> bool {
    root().join("tools/random_check.py").is_file()
}

fn check(arguments: &[&str], seed: Option<&str>) -> Output {
    // A fresh checkout may run this test before the gate has built the C library.
    // Build once for the tests that need it; the checker itself never builds or skips.
    if !arguments
        .iter()
        .any(|arg| matches!(*arg, "--self-test" | "--self-test-fault" | "--library"))
    {
        static C_LIBRARY: std::sync::Once = std::sync::Once::new();
        C_LIBRARY.call_once(|| {
            let build = Command::new("nice")
                .args([
                    "-n",
                    "10",
                    "cargo",
                    "build",
                    "--offline",
                    "--locked",
                    "-j",
                    "2",
                    "-p",
                    "ricemath-constants-capi",
                ])
                .current_dir(root())
                .output()
                .expect("build C library for random input tests");
            assert!(
                build.status.success(),
                "{}",
                String::from_utf8_lossy(&build.stderr)
            );
        });
    }
    let mut command = Command::new("python3");
    command
        .args(["-I", "tools/random_check.py"])
        .args(arguments)
        .current_dir(root())
        .env_remove("RICEMATH_RANDOM_SEED");
    if let Some(seed) = seed {
        command.env("RICEMATH_RANDOM_SEED", seed);
    }
    command.output().expect("python3 runs the random checker")
}

fn scratch(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("scratch directory timestamp")
        .as_nanos();
    let folder = root()
        .join("target/random-input-tests")
        .join(format!("{}-{stamp}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("create case table scratch folder");
    folder
}

#[test]
fn random_checker_contracts() {
    if !checkout() {
        return;
    }
    let run = check(&["--self-test"], None);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let text = String::from_utf8_lossy(&run.stdout);
    for contract in [
        "fresh seeds",
        "repeatable",
        "wrong result",
        "retries",
        "missing dependencies",
        "header coverage",
        "table cells",
    ] {
        assert!(
            text.contains(contract),
            "missing contract: {contract}: {text}"
        );
    }
}

#[test]
fn fresh_seeds_change_inputs_and_explicit_seed_replays_bytes() {
    // Given fresh or explicit seeds, when C cases run, then seed and table bytes follow the contract.
    if !checkout() {
        return;
    }
    let folder = scratch("seeds");
    let table = folder.join("cases.tsv");
    let mut fresh = Vec::new();
    for _ in 0..2 {
        let run = check(
            &[
                "--count",
                "3",
                "--table",
                table.to_str().expect("UTF-8 table path"),
            ],
            None,
        );
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stdout)
        );
        let output = String::from_utf8(run.stdout).expect("ASCII checker output");
        let seed = output.lines().next().expect("seed first line");
        assert!(seed.starts_with("random check: seed "));
        let bytes = std::fs::read(&table).expect("generated table");
        fresh.push((output, bytes));
    }
    assert_ne!(fresh[0].0.lines().next(), fresh[1].0.lines().next());
    // Ignore the seed header: the input cells themselves must differ too.
    assert_ne!(
        fresh[0]
            .1
            .split(|byte| *byte == b'\n')
            .skip(1)
            .collect::<Vec<_>>(),
        fresh[1]
            .1
            .split(|byte| *byte == b'\n')
            .skip(1)
            .collect::<Vec<_>>()
    );
    let seed = fresh[0]
        .0
        .lines()
        .next()
        .expect("seed line")
        .strip_prefix("random check: seed ")
        .expect("seed prefix");
    let replay = check(
        &[
            "--count",
            "3",
            "--table",
            table.to_str().expect("UTF-8 table path"),
        ],
        Some(seed),
    );
    assert!(replay.status.success());
    assert_eq!(replay.stdout, fresh[0].0.as_bytes());
    assert_eq!(std::fs::read(table).expect("replay table"), fresh[0].1);
}

#[test]
fn wrong_standin_exits_one_with_reproduction_details() {
    // Given a faulty stand-in, when the CLI runs, then its status and diagnostic permit replay.
    if !checkout() {
        return;
    }
    let run = check(&["--self-test-fault"], None);
    assert_eq!(run.status.code(), Some(1));
    let text = String::from_utf8(run.stdout).expect("ASCII failure output");
    let seed = text
        .lines()
        .next()
        .expect("seed line")
        .strip_prefix("random check: seed ")
        .expect("seed prefix");
    for field in [
        "probe_f32",
        "inputs",
        "actual",
        "expected",
        "difference",
        "limit",
        "[d:",
    ] {
        assert!(text.contains(field), "{text}");
    }
    assert!(text.ends_with(&format!("repeat with RICEMATH_RANDOM_SEED={seed}\n")));
}

#[test]
fn missing_library_fails() {
    // Given a missing C library, when checked, then the tool fails with a repeat seed.
    if !checkout() {
        return;
    }
    let run = check(
        &["--library", "target/no-such-random-check-library.so"],
        None,
    );
    assert_eq!(run.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&run.stdout).contains("repeat with RICEMATH_RANDOM_SEED="));
}

#[test]
fn gate_step_requires_python_tool_library_and_nonempty_table() {
    // Given absent dependencies or an empty table, when the gate step runs, then it fails.
    if !checkout() {
        return;
    }
    let folder = scratch("gate");
    let step = root().join("tools/gate.d/40-random-inputs.sh");
    let absent_python = Command::new("/bin/sh")
        .arg(&step)
        .current_dir(root())
        .env("PATH", &folder)
        .output()
        .expect("shell starts");
    assert!(!absent_python.status.success());
    assert!(String::from_utf8_lossy(&absent_python.stderr).contains("MISSING TOOL: python3"));
    let absent_tool = Command::new("/bin/sh")
        .arg(&step)
        .current_dir(&folder)
        .output()
        .expect("shell starts");
    assert!(!absent_tool.status.success());
    let python = folder.join("python3");
    // A Python stand-in reports success without writing any cases.
    std::fs::write(&python, "#!/bin/sh\nexit 0\n").expect("write Python stand-in");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&python, std::fs::Permissions::from_mode(0o755))
            .expect("make stand-in executable");
    }
    let empty_table = Command::new("/bin/sh")
        .arg(&step)
        .current_dir(root())
        .env("PATH", format!("{}:/usr/bin:/bin", folder.display()))
        .output()
        .expect("shell starts");
    assert!(
        !empty_table.status.success(),
        "gate must independently reject an absent table"
    );
    let fake_tools = folder.join("header-only/tools");
    std::fs::create_dir_all(&fake_tools).expect("create stand-in tool directory");
    std::fs::write(fake_tools.join("random_check.py"),
        "import pathlib, sys\nif '--table' in sys.argv:\n    pathlib.Path(sys.argv[-1]).write_text('# seed empty\\n')\n")
        .expect("write a stand-in that produces only a header");
    let header_only = Command::new("/bin/sh")
        .arg(&step)
        .current_dir(fake_tools.parent().expect("stand-in root"))
        .output()
        .expect("shell starts with real Python");
    assert!(!header_only.status.success());
    assert!(String::from_utf8_lossy(&header_only.stderr).contains("table has no case"));
}

#[test]
fn every_unsupported_header_export_has_a_reason() {
    // Given the C header, when its exports are classified, then all omissions are listed.
    if !checkout() {
        return;
    }
    let run = check(&["--count", "1"], None);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
    let output = String::from_utf8_lossy(&run.stdout);
    assert!(
        output.contains("no inputs: 0"),
        "all supported functions have a domain: {output}"
    );
    let generated = Command::new("python3")
        .args(["-I", "tools/oracle/random_ranges.py", "--check"])
        .current_dir(root())
        .output()
        .expect("range generator check runs");
    assert!(generated.status.success());
}

#[test]
fn reference_mode_is_repeatable_complete_and_needs_mpmath() {
    if !checkout() {
        return;
    }
    let first = check(&["--reference", "--complete"], Some("12345"));
    let second = check(&["--reference", "--complete"], Some("12345"));
    let text = String::from_utf8_lossy(&first.stdout).into_owned();
    assert!(first.status.success(), "{text}");
    assert_eq!(first.stdout, second.stdout);
    assert!(text.contains("reference: "), "{text}");
    assert!(text.contains("no line: 0"), "{text}");
    let other = check(&["--reference"], Some("12346"));
    assert_ne!(first.stdout, other.stdout);
    // A hidden mpmath gives the missing-tool line and exit 1, never a skip.
    let hidden = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; sys.modules['mpmath'] = None; \
             sys.argv = ['random_check.py', '--reference']; \
             runpy.run_path('tools/random_check.py', run_name='__main__')",
        ])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert_eq!(hidden.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&hidden.stdout).contains("MISSING TOOL: mpmath (version 1.3.0)")
    );
}

#[test]
fn programs_import_without_writing_and_keep_their_tables() {
    if !checkout() {
        return;
    }
    for name in ["codata_relations", "earlier_years", "named_constants"] {
        let path = format!("tools/oracle/{name}.py");
        let table = root().join(format!("tests/data/{name}.tsv"));
        let before = std::fs::read(&table).expect("stored table");
        let import = Command::new("python3")
            .args([
                "-I",
                "-c",
                &format!(
                    "import importlib.util as u; s = u.spec_from_file_location('m', '{path}'); \
                 m = u.module_from_spec(s); s.loader.exec_module(m)"
                ),
            ])
            .current_dir(root())
            .output()
            .expect("python3 runs");
        assert!(
            import.status.success(),
            "{}",
            String::from_utf8_lossy(&import.stderr)
        );
        assert_eq!(before, std::fs::read(&table).expect("stored table"));
        let run = Command::new("python3")
            .args(["-I", &path, "--check"])
            .current_dir(root())
            .output()
            .expect("python3 runs");
        assert!(
            run.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}
