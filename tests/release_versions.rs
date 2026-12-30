//! Every package file that has a version says the release version; one wrong file fails the test.

use std::fs;
use std::path::Path;
use std::process::Command;

const RELEASE: &str = "0.1.0";

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect("read")
}

/// The text of a joined file, made at run time by tools/parts.py (it is not in git).
fn joined(name: &str) -> String {
    let out = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf8")
}

/// The text after `prefix` on the first line that starts with it (after trimming), without quotes.
fn after(text: &str, prefix: &str) -> Option<String> {
    text.lines().find_map(|l| {
        l.trim().strip_prefix(prefix).map(|v| {
            v.trim()
                .trim_matches(|c| c == '"' || c == '\'' || c == ',' || c == ';')
                .to_string()
        })
    })
}

/// The version of the Cargo.lock package with this name.
fn lock_version(lock: &str, name: &str) -> Option<String> {
    let mut lines = lock.lines();
    while let Some(l) = lines.next() {
        if l == format!("name = \"{name}\"") {
            return after(lines.next()?, "version = ");
        }
    }
    None
}

fn tag(text: &str, open: &str, close: &str) -> Option<String> {
    let s = text.find(open)? + open.len();
    let e = text[s..].find(close)? + s;
    Some(text[s..e].to_string())
}

fn found() -> Vec<(String, Option<String>)> {
    let mut v: Vec<(String, Option<String>)> = Vec::new();
    for f in [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "excel-xll/Cargo.toml",
    ] {
        v.push((f.into(), after(&read(f), "version = ")));
    }
    let lock = read("Cargo.lock");
    for n in [
        "ricemath-constants",
        "ricemath-constants-capi",
        "ricemath-constants-wasm",
        "ricemath-constants-xll",
    ] {
        v.push((format!("Cargo.lock {n}"), lock_version(&lock, n)));
    }
    v.push((
        "python/pyproject.toml".into(),
        after(&read("python/pyproject.toml"), "version = "),
    ));
    for f in ["excel/package.json", "wasm/js/package.json"] {
        v.push((f.into(), after(&read(f), "\"version\":")));
    }
    v.push((
        "r/DESCRIPTION".into(),
        after(&read("r/DESCRIPTION"), "Version:"),
    ));
    let pm = "perl/lib/Math/RiceMath/Constants.pm";
    v.push((pm.into(), after(&read(pm), "our $VERSION =")));
    v.push((
        "perl/META.json".into(),
        after(&read("perl/META.json"), "\"version\" :"),
    ));
    let cs = "csharp/src/RiceMath.Constants.csproj";
    v.push((cs.into(), tag(&read(cs), "<Version>", "</Version>")));
    v.push((
        "ada/alire.toml".into(),
        after(&read("ada/alire.toml"), "version = "),
    ));
    v.push((
        "fortran/fpm.toml".into(),
        after(&read("fortran/fpm.toml"), "version = "),
    ));
    v.push((
        "CITATION.cff".into(),
        after(&read("CITATION.cff"), "version:"),
    ));
    v.push((
        ".zenodo.json".into(),
        after(&read(".zenodo.json"), "\"version\":"),
    ));
    let x = tag(&read("excel/manifest.xml"), "<Version>", "</Version>");
    v.push((
        "excel/manifest.xml (four parts)".into(),
        x.and_then(|s| s.strip_suffix(".0").map(str::to_string)),
    ));
    v
}

fn wrong(found: &[(String, Option<String>)], release: &str) -> Vec<String> {
    found
        .iter()
        .filter(|(_, v)| v.as_deref() != Some(release))
        .map(|(f, v)| format!("{f}: {v:?}"))
        .collect()
}

#[test]
fn every_package_file_has_the_release_version() {
    let f = found();
    assert!(f.len() >= 18);
    assert_eq!(wrong(&f, RELEASE), Vec::<String>::new());
}

#[test]
fn a_wrong_version_fails() {
    let mut f = found();
    f[0].1 = Some("0.1.1".into());
    assert_eq!(wrong(&f, RELEASE).len(), 1);
    f[1].1 = None;
    assert_eq!(wrong(&f, RELEASE).len(), 2);
}

#[test]
fn release_page_names_tags_and_workflows() {
    let page = read("docs/release-0.1.0.md");
    for w in [
        "`v0.1.0`",
        "`c-v0.1.0`",
        "`py-v0.1.0`",
        "`go/v0.1.0`",
        "npm",
        "`release`",
        "`release-ci`",
        "`C archives`",
        "`gate`",
        "Never delete a tag",
    ] {
        assert!(page.contains(w), "missing {w}");
    }
}

#[test]
fn changelog_has_one_release_section_and_no_unreleased() {
    let log = joined("CHANGELOG.md").replace("\n## Not released\n", "\n");
    assert_eq!(log.matches("\n## ").count(), 1);
    assert!(log.contains("## 0.1.0") && !log.contains("Unreleased"));
}

#[test]
fn crate_is_guarded_on_the_development_branch() {
    // The release copy on main removes this line; the development branch keeps it.
    assert!(read("Cargo.toml").contains("publish = false"));
}
