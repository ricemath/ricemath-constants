//! Every package file that has a version says the release version; one wrong file fails the test.

use std::fs;
use std::path::Path;

const RELEASE: &str = "0.1.0";

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).expect("read")
}

/// The text after `prefix` on the first line that starts with it (after trimming), without quotes.
fn after(text: &str, prefix: &str) -> Option<String> {
    text.lines().find_map(|l| {
        l.trim()
            .strip_prefix(prefix)
            .map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'' || c == ',' || c == ';').to_string())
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
    for f in ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml", "excel-xll/Cargo.toml"] {
        v.push((f.into(), after(&read(f), "version = ")));
    }
    let lock = read("Cargo.lock");
    for n in ["ricemath-constants", "ricemath-constants-capi", "ricemath-constants-wasm", "ricemath-constants-xll"] {
        v.push((format!("Cargo.lock {n}"), lock_version(&lock, n)));
    }
    v.push(("python/pyproject.toml".into(), after(&read("python/pyproject.toml"), "version = ")));
    for f in ["excel/package.json", "wasm/js/package.json"] {
        v.push((f.into(), after(&read(f), "\"version\":")));
    }
    v.push(("r/DESCRIPTION".into(), after(&read("r/DESCRIPTION"), "Version:")));
    let pm = "perl/lib/Math/RiceMath/Constants.pm";
    v.push((pm.into(), after(&read(pm), "our $VERSION =")));
    v.push(("perl/META.json".into(), after(&read("perl/META.json"), "\"version\" :")));
    let cs = "csharp/src/RiceMath.Constants.csproj";
    v.push((cs.into(), tag(&read(cs), "<Version>", "</Version>")));
    v.push(("ada/alire.toml".into(), after(&read("ada/alire.toml"), "version = ")));
    v.push(("fortran/fpm.toml".into(), after(&read("fortran/fpm.toml"), "version = ")));
    v.push(("CITATION.cff".into(), after(&read("CITATION.cff"), "version:")));
    v.push((".zenodo.json".into(), after(&read(".zenodo.json"), "\"version\":")));
    let x = tag(&read("excel/manifest.xml"), "<Version>", "</Version>");
    v.push(("excel/manifest.xml (four parts)".into(), x.and_then(|s| s.strip_suffix(".0").map(str::to_string))));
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
