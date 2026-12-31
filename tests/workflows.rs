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
<<<<<<< HEAD
        "npm.yml",
=======
        "cpan.yml",
        "nuget.yml",
        "maven.yml",
>>>>>>> e383ae03d7cf359dc769c5506f7bea95f19eb9de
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
    let rel = &all
        .iter()
        .find(|w| w.0 == "release-ci.yml")
        .expect("file")
        .1;
    assert!(rel.contains("tags: ['v*']") && rel.contains("workflow_dispatch"));
    assert!(!rel.contains("publish") && !rel.contains("contents: write"));
    let wh = &all.iter().find(|w| w.0 == "wheels.yml").expect("file").1;
    assert!(wh.contains("tags: ['py-v*']") && wh.contains("workflow_dispatch"));
    assert!(!wh.contains("contents: write"));
    let cr = &all.iter().find(|w| w.0 == "c-release.yml").expect("file").1;
    assert!(
        cr.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')")
    );
}

/// The text of the job `publish` in wheels.yml: from its header line to the end of the file.
fn publish_job() -> String {
    let all = workflows();
    let wh = &all.iter().find(|w| w.0 == "wheels.yml").expect("file").1;
    let start = wh.find("\n  publish:\n").expect("job publish");
    wh.get(start + 1..).expect("job text").to_string()
}

#[test]
fn only_the_publish_job_has_id_token_and_runs_only_for_py_tags() {
    // release.yml keeps its own trusted publishing for the crate; this checks only wheels.yml.
    let all = workflows();
    let job = publish_job();
    assert_eq!(job.matches("id-token: write").count(), 1);
    assert!(job.contains("needs: platform-wheels"));
    assert!(job.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(job.contains("environment: pypi"));
    let wh = &all.iter().find(|w| w.0 == "wheels.yml").expect("file").1;
    assert_eq!(wh.matches("id-token: write").count(), 1);
}

#[test]
fn publish_job_is_false_on_a_manual_run() {
    let job = publish_job();
    let cond = job
        .lines()
        .find_map(|l| l.trim().strip_prefix("if: "))
        .expect("condition");
    // A manual run has github.ref = refs/heads/<branch>, which does not start with refs/tags/py-v.
    assert_eq!(cond, "startsWith(github.ref, 'refs/tags/py-v')");
    assert!(!"refs/heads/dev-001".starts_with("refs/tags/py-v"));
}

#[test]
fn publish_version_step_rejects_a_wheel_of_another_version() {
    let job = publish_job();
    let run = job
        .split("name: The version of each wheel is the version of the tag\n        run: |\n")
        .nth(1)
        .expect("version step");
    let mut body = String::new();
    for l in run.lines().take_while(|l| l.starts_with("          ")) {
        body.push_str(l.trim_start());
        body.push('\n');
    }
    let dir = std::env::temp_dir().join(format!("wheels-version-{}", std::process::id()));
    let dist = dir.join("dist");
    fs::create_dir_all(&dist).expect("dist");
    fs::write(dist.join("pyrmathconstants-0.2.0-py3-none-any.whl"), b"").expect("wheel");
    let script = dir.join("step.sh");
    fs::write(&script, format!("set -eu\n{body}")).expect("script");
    let run_step = |tag: &str| {
        std::process::Command::new("sh")
            .arg(&script)
            .current_dir(&dir)
            .env("GITHUB_REF_NAME", tag)
            .status()
            .expect("sh")
    };
    assert!(!run_step("py-v0.1.0").success(), "other version must fail");
    assert!(
        run_step("py-v0.2.0").success(),
        "matching version must pass"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pyproject_names_the_repository_and_keeps_the_version() {
    let text = root_file("python/pyproject.toml");
    assert!(text.contains("[project.urls]"));
    assert!(text.contains("Homepage = \"https://ricemath.com\""));
    assert!(text.contains("Repository = \"https://github.com/ricemath/ricemath-constants\""));
    assert!(text.contains("version = \"0.1.0\""));
}

fn arm64_gate(flag: Option<&str>) -> std::process::Output {
    let gate = root_file("tools/gate.sh");
    let start = gate.find("step \"ARM64:").expect("ARM64 title");
    let rest = gate.get(start..).expect("ARM64 block");
    let end = rest.find("step \"C library:").expect("next gate step");
    let block = rest.get(..end).expect("ARM64 block end");
    let last = gate.lines().last().expect("gate final line");
    // Stub expensive tools while executing the actual ARM64 shell block.
    let script = format!(
        "set -eu\nstep() {{ printf '\\n== %s\\n' \"$1\"; }}\ncommand() {{ test \"${{RICEMATH_ARM64:-}}\" = 1; }}\n\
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

/// Names `LIB_*` that a text uses but does not define (in an `env:` line `NAME: value`).
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used = Vec::new();
    for part in text.split("LIB_").skip(1) {
        let name: String = part
            .chars()
            .take_while(|c| c.is_ascii_uppercase() || *c == '_' || c.is_ascii_digit())
            .collect();
        if !name.is_empty() {
            used.push(format!("LIB_{name}"));
        }
    }
    used.sort();
    used.dedup();
    used.retain(|n| !text.contains(&format!("{n}: ")));
    used
}

/// The jobs of a workflow: the text from each 2-space job header to the next one.
fn jobs(text: &str) -> Vec<&str> {
    let mut starts: Vec<usize> = Vec::new();
    let mut pos = 0;
    let mut in_jobs = false;
    for line in text.split_inclusive('\n') {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            starts.push(pos);
        }
        pos += line.len();
    }
    starts.push(text.len());
    starts
        .windows(2)
        .filter_map(|w| text.get(w[0]..w[1]))
        .collect()
}

/// Problems of one job: a tool that is called but not installed by an earlier step.
fn job_problems(job: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let code: Vec<&str> = job
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let code = code.join("\n");
    let first = |needle: &str| code.find(needle);
    if let Some(at) = first("-m pytest") {
        if !code
            .get(..at)
            .is_some_and(|b| b.contains("pip install pytest"))
        {
            bad.push("pytest is not installed in an earlier step".to_string());
        }
    }
    if let Some(at) = first("cpanm ") {
        let before = code.get(..at).unwrap_or("");
        let installs = before.contains("install cpanminus") || before.contains("cpanminus");
        if !installs || !code.contains("PERL5LIB") || !code.contains("GITHUB_ENV") {
            bad.push("cpanm has no install step or no PERL5LIB in GITHUB_ENV".to_string());
        }
    }
    let uses_java = code.lines().any(|l| {
        ["javac ", "java ", "mvn "].iter().any(|t| {
            l.trim_start().trim_start_matches("- run: ").starts_with(t)
                || l.contains(&format!("&& {t}"))
        })
    });
    if uses_java && !code.contains("actions/setup-java@") {
        bad.push("java tool without a setup-java step".to_string());
    }
    bad
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    for (name, text) in workflows() {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{name}: undefined {missing:?}");
    }
}

#[test]
fn an_undefined_lib_name_is_found_and_named() {
    let text = "env:\n  LIB_A: x\nrun: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn every_job_installs_the_tools_that_it_calls() {
    for (name, text) in workflows() {
        for job in jobs(&text) {
            let head = job.lines().next().unwrap_or("").trim().to_string();
            let bad = job_problems(job);
            assert!(bad.is_empty(), "{name} {head} {bad:?}");
        }
    }
}

#[test]
fn a_job_with_an_uninstalled_tool_is_found() {
    let job = "  t:\n    steps:\n      - run: cpanm Foo\n      - run: python -m pytest\n      - run: javac A.java\n";
    assert_eq!(job_problems(job).len(), 3);
}

#[test]
fn c_release_matrix_has_arm_windows_and_the_x86_64_levels() {
    let all = workflows();
    let cr = &all.iter().find(|w| w.0 == "c-release.yml").expect("file").1;
    assert!(cr.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n            shared: dll\n            static: lib"));
    assert!(cr.contains("-arch=$arch") && cr.contains("$arch = 'arm64'"));
    assert_eq!(cr.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            cr.matches(&format!("level: {level}\n")).count(),
            2,
            "{level}"
        );
    }
    assert_eq!(cr.matches("rustflags: -C target-cpu=x86-64-v").count(), 4);
    assert_eq!(cr.matches("-C target-feature=-fma").count(), 4);
    assert!(!cr.contains("target-cpu=native"));
    assert!(cr.contains("package=\"${package}-${LEVEL}\""));
    assert!(cr.contains("-eq 10"));
}

#[test]
fn npm_manual_run_is_dry_and_publish_is_tag_only() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("npm workflow check skipped: .github is absent from this crate archive");
        return;
    }
    let text = root_file(".github/workflows/npm.yml");
    let (build, publish) = text.split_once("\n  publish:\n").expect("publish job");
    assert!(build.contains("tags: ['npm-v*']"));
    assert!(build.contains("workflow_dispatch:"));
    assert!(build.contains("if: github.event_name == 'workflow_dispatch'\n        run: npm publish --dry-run --access public"));
    assert!(!build.contains("id-token: write"));
    for line in build.lines().filter(|line| line.contains("npm publish")) {
        assert!(line.contains("--dry-run"), "build must never publish");
    }
    assert!(publish.contains("needs: build"));
    assert!(
        publish.contains("if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')")
    );
    assert!(publish.contains("environment: npm"));
    assert_eq!(publish.matches("id-token: write").count(), 1);
    assert!(publish.contains(
        "if: github.event_name == 'push'\n        run: npm publish --provenance --access public"
    ));
    assert!(!text.contains("NODE_AUTH_TOKEN") && !text.contains("secrets."));
    assert!(build.contains("RICEMATH_CONSTANTS_RESULTS="));
    assert!(build.contains("node --test wasm/js/test/package.mjs"));
    assert_eq!(text.matches("bash wasm/build-npm.sh").count(), 2);
    assert!(build.contains("npm-v${v}"));
}

#[test]
fn npm_tag_step_checks_the_package_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("npm tag check skipped: .github is absent from this crate archive");
        return;
    }
    let text = root_file(".github/workflows/npm.yml");
    let body = text.split_once("        run: |\n").expect("tag script").1;
    let mut script = String::new();
    for line in body
        .lines()
        .take_while(|line| line.starts_with("          "))
    {
        script.push_str(line.trim_start());
        script.push('\n');
    }
    let version = root_file("Cargo.toml")
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .expect("crate version")
        .trim_end_matches('"')
        .to_string();
    for (tag, success) in [
        (format!("npm-v{version}"), true),
        (format!("npm-v{version}-mismatch"), false),
    ] {
        let output = std::process::Command::new("bash")
            .args(["-eu", "-c", &script])
            .current_dir(root)
            .env("REF_NAME", tag)
            .output()
            .expect("tag script runs");
        assert_eq!(output.status.success(), success, "{:?}", output.stderr);
    }
}
