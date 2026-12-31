//! The Java package: the version of pom.xml, the names of the pom and the workflow, the gate step.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn cargo_version() -> String {
    let text = fs::read_to_string(root().join("Cargo.toml")).expect("Cargo.toml");
    let line = text
        .lines()
        .find(|l| l.starts_with("version = "))
        .expect("version line");
    line.split('"').nth(1).expect("version").to_string()
}

fn read_if_folder(folder: &str, file: &str) -> Option<String> {
    if !Path::new(&root()).join(folder).is_dir() {
        println!("{folder} is not in this tree: check skipped");
        return None;
    }
    Some(fs::read_to_string(root().join(file)).unwrap_or_else(|_| panic!("{file} is missing")))
}

#[test]
fn pom_names_and_version_follow_cargo() {
    let Some(pom) = read_if_folder("java", "java/pom.xml") else {
        return;
    };
    assert!(pom.contains("<groupId>com.ricemath</groupId>"));
    assert!(pom.contains("<artifactId>ricemath-constants</artifactId>"));
    assert!(pom.contains(&format!("<version>{}</version>", cargo_version())));
    assert!(pom.contains("https://github.com/ricemath/ricemath-constants"));
    assert!(!pom.contains("<dependencies>"));
    assert!(pom.contains("MIT") && pom.contains("Apache-2.0"));
}

#[test]
fn maven_workflow_uses_the_names_of_this_repository() {
    let Some(wf) = read_if_folder(".github", ".github/workflows/maven.yml") else {
        return;
    };
    for want in [
        "-p ricemath-constants-capi",
        "libricemath_constants_capi.so",
        "ricemath_constants_capi.dll",
        "com/ricemath/ricemath-constants/",
        "startsWith(github.ref, 'refs/tags/v')",
    ] {
        assert!(wf.contains(want), "maven.yml: {want}");
    }
    assert!(!wf.contains("beams"));
}

#[test]
fn loader_reads_the_platform_folder_of_the_jar() {
    let Some(src) = read_if_folder(
        "java",
        "java/src/main/java/com/ricemath/constants/Loader.java",
    ) else {
        return;
    };
    assert!(src.contains("\"/native/\" + platform()"));
    assert!(src.contains("x86_64") && src.contains("aarch64"));
}
