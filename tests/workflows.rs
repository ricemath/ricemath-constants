//! Checks of the workflow files in `.github/workflows/`: pinned actions, own files, names of this repository.

use std::fs;
use std::path::Path;

fn workflows() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).expect("workflow folder") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((name, fs::read_to_string(&path).expect("read")));
        }
    }
    out
}

fn root_file(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect("read")
}

#[test]
fn files_exist() {
    let names: Vec<String> = workflows().into_iter().map(|w| w.0).collect();
    for want in [
        "platform-tests.yml",
        "platform-wheels.yml",
        "release-ci.yml",
        "wheels.yml",
        "c-release.yml",
    ] {
        assert!(names.iter().any(|n| n == want), "missing {want}");
    }
}

#[test]
fn every_action_has_a_full_commit_id() {
    for (name, text) in workflows() {
        for line in text.lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(rest) = t.strip_prefix("uses:") else {
                continue;
            };
            let target = rest.split('#').next().expect("part").trim();
            if target.starts_with("./") {
                continue;
            }
            let (_, sha) = target
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: no @ in {target}"));
            assert!(
                sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
                "{name}: {target}"
            );
        }
    }
}

#[test]
fn no_workflow_of_another_repository_and_no_retired_runner() {
    for (name, text) in workflows() {
        assert!(!text.contains("uses: ricemath/"), "{name}: uses ricemath/");
        for retired in ["macos-13", "macos-14"] {
            assert!(!text.contains(retired), "{name}: {retired}");
        }
    }
}

#[test]
fn names_are_those_of_this_repository() {
    let root = root_file("Cargo.toml");
    let capi = root_file("capi/Cargo.toml");
    let wasm = root_file("wasm/Cargo.toml");
    let py = root_file("python/pyproject.toml");
    assert!(root.contains("name = \"ricemath-constants\""));
    assert!(
        capi.contains("name = \"ricemath-constants-capi\"")
            && capi.contains("name = \"ricemath_constants_capi\"")
    );
    assert!(wasm.contains("name = \"ricemath-constants-wasm\""));
    assert!(py.contains("name = \"pyrmathconstants\""));
    let all = workflows();
    let get = |n: &str| all.iter().find(|w| w.0 == n).expect("file").1.clone();
    let ci = get("release-ci.yml");
    assert!(ci.contains("./.github/workflows/platform-tests.yml"));
    assert!(ci.contains("crate-name: ricemath-constants\n"));
    assert!(ci.contains("c-library-package: ricemath-constants-capi\n"));
    assert!(ci.contains("wasm-package: ricemath-constants-wasm\n"));
    let wh = get("wheels.yml");
    assert!(wh.contains("./.github/workflows/platform-wheels.yml"));
    for want in [
        "package-kind: ctypes",
        "library-stem: ricemath_constants_capi",
        "c-library-package: ricemath-constants-capi",
        "c-library-dir: capi",
        "python-package: pyrmathconstants",
    ] {
        assert!(wh.contains(want), "wheels.yml: {want}");
    }
    let cr = get("c-release.yml");
    for want in [
        "LIB_CAPI_PACKAGE: ricemath-constants-capi",
        "LIB_CAPI_FILE: ricemath_constants_capi",
        "LIB_HEADER: ricemath_constants.h",
    ] {
        assert!(cr.contains(want), "c-release.yml: {want}");
    }
    for (name, text) in &all {
        assert!(
            !text.contains("ricemath-roots") && !text.contains("ricemath-beams"),
            "{name}"
        );
    }
}

#[test]
fn only_a_tag_publishes_and_callers_do_not_publish() {
    let all = workflows();
    for n in ["release-ci.yml", "wheels.yml"] {
        let t = &all.iter().find(|w| w.0 == n).expect("file").1;
        assert!(
            t.contains("tags: ['v*']") && t.contains("workflow_dispatch"),
            "{n}"
        );
        assert!(
            !t.contains("publish") && !t.contains("contents: write"),
            "{n}"
        );
    }
    let cr = &all.iter().find(|w| w.0 == "c-release.yml").expect("file").1;
    assert!(
        cr.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
}

fn arm64_gate(flag: Option<&str>) -> std::process::Output {
    let gate = root_file("tools/gate.sh");
    let start = gate.find("echo \"== ARM64:").expect("ARM64 title");
    let rest = gate.get(start..).expect("ARM64 block");
    let end = rest.find("echo \"== C library:").expect("next gate step");
    let block = rest.get(..end).expect("ARM64 block end");
    let last = gate.lines().last().expect("gate final line");
    // Stub expensive tools while executing the actual ARM64 shell block.
    let script = format!(
        "set -eu\ncommand() {{ test \"${{RICEMATH_ARM64:-}}\" = 1; }}\n\
         rustup() {{ echo aarch64-unknown-linux-gnu; }}\n\
         nice() {{ printf '%s\\n' \"$*\"; }}\n\
         {block}\necho later-gate-steps\n{last}\n"
    );
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", &script]).env_remove("RICEMATH_ARM64");
    if let Some(value) = flag {
        cmd.env("RICEMATH_ARM64", value);
    }
    cmd.output().expect("run ARM64 block")
}

#[test]
fn arm64_gate_skips_unless_flag_is_exactly_one_and_continues() {
    for flag in [None, Some(""), Some("0"), Some("true"), Some("01")] {
        let out = arm64_gate(flag);
        assert!(out.status.success(), "{flag:?}: {:?}", out.stderr);
        let text = String::from_utf8(out.stdout).expect("shell output");
        assert!(text.contains("ARM64 tests: not run here, they run in the release gate"));
        assert!(!text.contains("cargo test"), "ran ARM64 tests: {flag:?}");
        assert!(text.ends_with("later-gate-steps\n\nGATE GREEN\n"));
    }
}

#[test]
fn arm64_gate_runs_existing_command_when_enabled() {
    let out = arm64_gate(Some("1"));
    assert!(out.status.success(), "{:?}", out.stderr);
    let text = String::from_utf8(out.stdout).expect("shell output");
    assert!(text.contains(
        "-n 10 cargo test --offline --locked -j 2 -p ricemath-constants --target aarch64-unknown-linux-gnu"
    ));
    assert!(!text.contains("ARM64 tests: not run here"));
    assert!(text.ends_with("later-gate-steps\n\nGATE GREEN\n"));
}

#[test]
fn gate_workflows_enable_arm64_for_releases() {
    let release = root_file(".github/workflows/release.yml");
    assert!(release.contains(
        "      - name: Gate\n        env:\n          RICEMATH_ARM64: '1'\n        run: tools/gate.sh"
    ));
    let ci = root_file(".github/workflows/ci.yml");
    assert!(ci.contains("runs-on: ubuntu-24.04"));
    assert!(ci.contains("image: ghcr.io/ricemath/ricemath-gate@sha256:"));
    assert!(ci.contains("- run: bash .github/workflows/gate-setup.sh\n      - name: Gate"));
    let gate = root_file("tools/gate.sh");
    assert!(gate.contains("if [ -d \"$RICEMATH_JS_TOOLS/node_modules\" ]; then"));
    assert!(gate.contains("ln -s \"$RICEMATH_JS_TOOLS/node_modules\" excel/node_modules"));
    assert!(gate.contains("ln -s \"$RICEMATH_JS_TOOLS\" excel/node_modules"));
    assert!(ci.contains(
        "      - name: Gate\n        env:\n          RICEMATH_ARM64: ${{ (startsWith(github.ref, 'refs/tags/') || startsWith(github.ref, 'refs/heads/release/')) && '1' || '0' }}\n        run: tools/gate.sh"
    ));
}
