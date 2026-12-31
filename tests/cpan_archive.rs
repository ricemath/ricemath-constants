//! CPAN archive contents and release workflow stay usable without the checkout.
use std::{fs, path::Path};

#[test]
fn cpan_archive_has_install_files_and_safe_workflow() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("CPAN checks skipped: perl/ is absent from the crate archive");
        return;
    }
    let manifest = fs::read_to_string(root.join("perl/MANIFEST")).expect("CPAN manifest");
    for name in [
        "Changes",
        "LICENSE",
        "README.md",
        "Makefile.PL",
        "META.json",
        "t/04-loader.t",
    ] {
        assert!(manifest.lines().any(|line| line == name), "missing {name}");
        assert!(root.join("perl").join(name).is_file(), "absent {name}");
    }
    let workflow =
        fs::read_to_string(root.join(".github/workflows/cpan.yml")).expect("CPAN workflow");
    for text in [
        "environment: cpan",
        "needs: test",
        "refs/tags/perl-v",
        "FFI::CheckLib",
        "make distcheck",
        "RICEMATH_CONSTANTS_LIB",
        "archive_version",
        "exists=true",
    ] {
        assert!(workflow.contains(text), "missing workflow guard {text}");
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).expect("Makefile.PL");
    assert!(
        !makefile.contains("'Alien::RiceMath' =>"),
        "Alien is optional"
    );
    assert!(makefile.contains("Kevin J. Rice <info@ricemath.com>"));
}

#[test]
fn cpan_tag_version_checks_reject_missing_extra_and_wrong_archives() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join(".github").is_dir() {
        eprintln!("CPAN workflow checks skipped: .github/ is absent from the crate archive");
        return;
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).expect("workflow");
    let body: String = workflow
        .split("name: Verify tag version\n        shell: bash\n        run: |\n")
        .nth(1)
        .expect("version check step")
        .lines()
        .take_while(|line| line.starts_with("          "))
        .fold(String::new(), |mut body, line| {
            body.push_str(line.strip_prefix("          ").expect("indent"));
            body.push('\n');
            body
        });
    let dir = std::env::temp_dir().join(format!("cpan-version-{}", std::process::id()));
    let dist = dir.join("dist");
    fs::create_dir_all(&dist).expect("temporary distribution folder");
    let check = |tag| {
        std::process::Command::new("bash")
            .args(["-c", &body])
            .env("GITHUB_REF_NAME", tag)
            .current_dir(&dir)
            .output()
            .expect("execute version guard")
            .status
            .success()
    };
    assert!(!check("v0.1.0"), "missing archive must fail");
    let archive = dist.join("Math-RiceMath-Constants-0.1.0.tar.gz");
    fs::write(&archive, []).expect("archive name for version test");
    assert!(check("v0.1.0"));
    assert!(check("perl-v0.1.0"));
    assert!(!check("v0.2.0"), "wrong archive version must fail");
    fs::write(dist.join("Math-RiceMath-Constants-0.2.0.tar.gz"), []).expect("second archive");
    assert!(!check("v0.1.0"), "ambiguous archives must fail");
    fs::remove_dir_all(dir).expect("clean temporary version test folder");
    assert!(workflow.contains("if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/perl-v'))"));
    assert_eq!(
        workflow
            .matches("if: steps.metacpan.outputs.exists != 'true'")
            .count(),
        2
    );
}
