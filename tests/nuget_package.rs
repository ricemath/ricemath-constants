//! Given the checkout, the `NuGet` package and workflow retain the package replay contract.
use std::{fs, path::Path};

fn checkout_file(name: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = name.split('/').next().expect("folder");
    if !root.join(folder).is_dir() {
        println!("SKIP: {folder} is absent from the crate package");
        return None;
    }
    Some(fs::read_to_string(root.join(name)).expect("required checkout file"))
}

#[test]
fn given_package_sources_when_packed_then_metadata_and_native_layout_are_explicit() {
    let Some(project) = checkout_file("csharp/src/RiceMath.Constants.csproj") else {
        return;
    };
    for required in [
        "<PackageId>RiceMath.Constants</PackageId>",
        "<Authors>Kevin J. Rice</Authors>",
        "<PackageReadmeFile>README.md</PackageReadmeFile>",
        "<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>",
        "<GenerateDocumentationFile>true</GenerateDocumentationFile>",
        "$(NativeDir)",
        "runtimes/",
    ] {
        assert!(project.contains(required), "missing {required}");
    }
    assert!(!project.contains("PackageReference"));
}

#[test]
fn given_package_script_when_replayed_then_only_the_local_package_is_used() {
    let Some(script) = checkout_file("csharp/pack.sh") else {
        return;
    };
    for required in [
        "unset RICEMATH_CONSTANTS_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH",
        "--source \"$out/pkg\"",
        "<PackageReference Include=\"RiceMath.Constants\"",
        "<RestorePackagesPath>$out/pkgcache</RestorePackagesPath>",
        "ricemath-constants-wasm --example rust_results",
        "RUST_RESULTS=\"$tsv\" dotnet",
        "no package dependency",
    ] {
        assert!(script.contains(required), "missing {required}");
    }
    assert!(!script.contains("ProjectReference"));
}

#[test]
fn given_workflow_when_run_then_five_platforms_are_tested_without_publishing() {
    let Some(workflow) = checkout_file(".github/workflows/nuget.yml") else {
        return;
    };
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(workflow.contains(&format!("rid: {rid}")), "missing {rid}");
    }
    for required in [
        "needs: build",
        "merge-multiple: true",
        "bash csharp/pack.sh target/csharp/native",
        "name: nuget-package",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    assert!(!workflow.contains("nuget push"));
}
