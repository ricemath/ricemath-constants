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
    for name in ["Changes", "LICENSE", "README.md", "Makefile.PL", "META.json", "t/04-loader.t"] {
        assert!(manifest.lines().any(|line| line == name), "missing {name}");
        assert!(root.join("perl").join(name).is_file(), "absent {name}");
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).expect("CPAN workflow");
    for text in ["environment: cpan", "needs: test", "refs/tags/perl-v", "FFI::CheckLib", "make distcheck", "RICEMATH_CONSTANTS_LIB", "archive_version", "exists=true"] {
        assert!(workflow.contains(text), "missing workflow guard {text}");
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).expect("Makefile.PL");
    assert!(!makefile.contains("'Alien::RiceMath' =>"), "Alien is optional");
    assert!(makefile.contains("Kevin J. Rice <info@ricemath.com>"));
}
