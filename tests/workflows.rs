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
