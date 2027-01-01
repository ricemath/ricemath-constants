//! Given table rows, batch calls preserve the scalar bits and isolate errors.
use ricemath_constants::{batch::*, *};

type BatchCall = fn(&[Constant], &mut [f64]) -> Result<(), BatchError>;
type CallPair = (BatchCall, fn(Constant) -> f64);

#[test]
fn scalar_bits_at_requested_lengths() {
    for n in [0, 1, 63, 64, 65, 200] {
        let constants: Vec<_> = Constant::ALL.iter().copied().cycle().take(n).collect();
        let years = vec![codata_year(); n];
        let mut out = vec![f64::NAN; n];
        let calls: [CallPair; 3] = [
            (value_batch, value),
            (uncertainty_batch, uncertainty),
            (relative_uncertainty_batch, relative_uncertainty),
        ];
        for (batch, scalar) in calls {
            assert_eq!(batch(&constants, &mut out), Ok(()));
            for (&c, &v) in constants.iter().zip(&out) {
                assert_eq!(v.to_bits(), scalar(c).to_bits());
            }
        }
        assert_eq!(value_in_batch(&constants, &years, &mut out), Ok(()));
        for (&c, &v) in constants.iter().zip(&out) {
            assert_eq!(v.to_bits(), value_in(c, codata_year()).unwrap().to_bits());
        }
        let constants = vec![Constant::FineStructureConstant; n];
        let from = vec![ricemath_constants::years()[0]; n];
        assert_eq!(
            change_in_sigma_batch(&constants, &from, &years, &mut out),
            Ok(())
        );
        for &v in &out {
            assert_eq!(
                v.to_bits(),
                change_in_sigma(
                    Constant::FineStructureConstant,
                    from.first().copied().unwrap_or(0),
                    codata_year()
                )
                .unwrap()
                .to_bits()
            );
        }
    }
}

#[test]
fn every_length_error_leaves_output_unchanged() {
    let c = [Constant::Planck];
    let y = [codata_year()];
    let mut out = [f64::INFINITY; 2];
    for batch in [value_batch, uncertainty_batch, relative_uncertainty_batch] {
        assert!(matches!(
            batch(&c, &mut out),
            Err(BatchError::Length { input: "out", .. })
        ));
        assert!(out.iter().all(|v| v.is_infinite()));
        assert!(batch(&c, &mut []).is_err());
    }
    for (c, y, n) in [
        (&c[..], &[][..], 1),
        (&[][..], &y[..], 0),
        (&c[..], &y[..], 2),
        (&c[..], &y[..], 0),
    ] {
        assert!(value_in_batch(c, y, &mut out[..n]).is_err());
        assert!(out.iter().all(|v| v.is_infinite()));
    }
    for (c, from, to, n) in [
        (&c[..], &[][..], &y[..], 1),
        (&c[..], &y[..], &[][..], 1),
        (&[][..], &y[..], &y[..], 0),
        (&c[..], &y[..], &y[..], 2),
        (&c[..], &y[..], &y[..], 0),
    ] {
        assert!(change_in_sigma_batch(c, from, to, &mut out[..n]).is_err());
        assert!(out.iter().all(|v| v.is_infinite()));
    }
}

#[test]
fn invalid_rows_are_nan_and_first_error_is_returned_after_all_rows() {
    let c = [Constant::FineStructureConstant; 5];
    let mut y = [codata_year(); 5];
    y[1] = 0;
    y[3] = u16::MAX;
    let mut out = [f64::INFINITY; 5];
    assert_eq!(
        value_in_batch(&c, &y, &mut out),
        Err(BatchError::Element {
            index: 1,
            error: value_in(c[1], y[1]).unwrap_err(),
        })
    );
    for (i, v) in out.iter().enumerate() {
        match value_in(c[i], y[i]) {
            Ok(expected) => assert_eq!(v.to_bits(), expected.to_bits()),
            Err(_) => assert!(v.is_nan()),
        }
    }
    let from = [years()[0]; 5];
    assert_eq!(
        change_in_sigma_batch(&c, &from, &y, &mut out),
        Err(BatchError::Element {
            index: 1,
            error: change_in_sigma(c[1], from[1], y[1]).unwrap_err(),
        })
    );
    for (i, v) in out.iter().enumerate() {
        match change_in_sigma(c[i], from[i], y[i]) {
            Ok(expected) => assert_eq!(v.to_bits(), expected.to_bits()),
            Err(_) => assert!(v.is_nan()),
        }
    }
    let exact = [Constant::SpeedOfLight];
    assert!(matches!(
        change_in_sigma_batch(&exact, &[codata_year()], &[codata_year()], &mut out[..1]),
        Err(BatchError::Element { index: 0, .. })
    ));
    assert!(out[0].is_nan());
}

#[test]
fn benchmark_page_has_decisions_and_reasons() {
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .unwrap();
    for name in [
        "value",
        "uncertainty",
        "relative_uncertainty",
        "value_in",
        "change_in_sigma",
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .unwrap();
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert!(cells[3].starts_with("Yes") || cells[3] == "No", "{row}");
        assert!(!cells[2].is_empty() && !cells[4].is_empty(), "{row}");
    }
    assert!(page.contains("No timing or speedup was"));
}

#[test]
fn single_invalid_row_leaves_neighbors_unchanged() {
    for n in [1, 63, 64, 65, 200] {
        for bad in [0, n / 2, n - 1] {
            let constants = vec![Constant::FineStructureConstant; n];
            let from = vec![years()[0]; n];
            let mut to = vec![codata_year(); n];
            to[bad] = 0;
            let mut out = vec![f64::INFINITY; n];
            for change in [false, true] {
                let result = if change {
                    change_in_sigma_batch(&constants, &from, &to, &mut out)
                } else {
                    value_in_batch(&constants, &to, &mut out)
                };
                let expected_error = if change {
                    change_in_sigma(constants[bad], from[bad], to[bad]).unwrap_err()
                } else {
                    value_in(constants[bad], to[bad]).unwrap_err()
                };
                assert_eq!(
                    result,
                    Err(BatchError::Element {
                        index: bad,
                        error: expected_error
                    })
                );
                for (i, &got) in out.iter().enumerate() {
                    if i == bad {
                        assert!(got.is_nan());
                    } else {
                        let expected = if change {
                            change_in_sigma(constants[i], from[i], to[i]).unwrap()
                        } else {
                            value_in(constants[i], to[i]).unwrap()
                        };
                        assert_eq!(got.to_bits(), expected.to_bits());
                    }
                }
            }
        }
    }
}

#[test]
fn matlab_scalar_gateway_accepts_header_with_batch_exports() {
    // Given scalar and batch C exports, generation keeps MATLAB's scalar gateway current.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_matlab.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs the MATLAB generator");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn excel_scalar_registry_accepts_types_with_batch_exports() {
    // Given batch exports, Excel generation documents buffer calls outside the worksheet registry.
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/gen_excel.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs the Excel generator");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn excel_batch_exports_have_reasons_and_scalar_range_alternatives() {
    // Given batch exports, the generated page explains each omission and preserves scalar range calls.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("excel/README.md")).unwrap();
    let registry = std::fs::read_to_string(root.join("excel/src/registry.ts")).unwrap();
    for (batch, scalar) in [
        ("valueBatch", "VALUE"),
        ("uncertaintyBatch", "UNCERTAINTY"),
        ("relativeUncertaintyBatch", "RELATIVE_UNCERTAINTY"),
        ("valueInBatch", "VALUE_IN"),
        ("changeInSigmaBatch", "CHANGE_IN_SIGMA"),
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{batch}`:")))
            .unwrap();
        assert!(
            row.contains("caller-owned Float64Array") && row.contains("range"),
            "{row}"
        );
        assert!(!registry.contains(&format!("call: lib.{batch} ")));
        assert!(registry.contains(&format!("id: '{scalar}',")));
    }
}

#[test]
fn go_page_explains_batch_omissions_and_scalar_alternatives() {
    // Given Rust batch calls, the Go page names each omission and its scalar loop alternative.
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/go/README.md")).unwrap();
    for (batch, scalar) in [
        ("ValueBatch", "Value"),
        ("UncertaintyBatch", "Uncertainty"),
        ("RelativeUncertaintyBatch", "RelativeUncertainty"),
        ("ValueInBatch", "ValueIn"),
        ("ChangeInSigmaBatch", "ChangeInSigma"),
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{batch}`: ")))
            .unwrap_or_else(|| panic!("Go page has no reason for {batch}"));
        assert!(row.contains(&format!("`{scalar}`")), "{row}");
        assert!(row.contains("loop") && row.contains("Go"), "{row}");
    }
}

#[test]
fn perl_page_explains_batch_omissions_and_scalar_alternatives() {
    // Given Rust batch calls, Perl users can find each omission and its scalar loop alternative.
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/perl/README.md")).unwrap();
    for scalar in [
        "value",
        "uncertainty",
        "relative_uncertainty",
        "value_in",
        "change_in_sigma",
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{scalar}_batch`: ")))
            .unwrap_or_else(|| panic!("Perl page has no reason for {scalar}_batch"));
        assert!(row.contains(&format!("`{scalar}`")), "{row}");
        assert!(row.contains("loop") && row.contains("Perl"), "{row}");
    }
}

#[test]
fn matlab_page_explains_batch_omissions_and_array_alternatives() {
    // Given C batch exports, MATLAB users can find each omission and its array alternative.
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/matlab/README.md")).unwrap();
    for scalar in [
        "value",
        "uncertainty",
        "relative_uncertainty",
        "value_in",
        "change_in_sigma",
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{scalar}_batch`: ")))
            .unwrap_or_else(|| panic!("MATLAB page has no reason for {scalar}_batch"));
        assert!(row.contains(&format!("`{scalar}`")), "{row}");
        assert!(row.contains("array") && row.contains("MATLAB"), "{row}");
    }
}

#[test]
fn csharp_page_explains_batch_omissions_and_scalar_alternatives() {
    // Given C batch exports, C# users can find each omission and its scalar loop alternative.
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/csharp/README.md")).unwrap();
    for (batch, scalar) in [
        ("value_batch", "Value"),
        ("uncertainty_batch", "Uncertainty"),
        ("relative_uncertainty_batch", "RelativeUncertainty"),
        ("value_in_batch", "ValueIn"),
        ("change_in_sigma_batch", "ChangeInSigma"),
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{batch}`: ")))
            .unwrap_or_else(|| panic!("C# page has no reason for {batch}"));
        assert!(row.contains(&format!("`Codata.{scalar}`")), "{row}");
        assert!(row.contains("loop") && row.contains("C#"), "{row}");
    }
}

#[test]
fn csharp_header_coverage_accepts_documented_batch_omissions() {
    // Given the C header, the C# coverage check requires a method or a documented reason.
    let output = std::process::Command::new("dotnet")
        .args([
            "run",
            "--project",
            "csharp/tests",
            "-p:RestoreSources=",
            "--",
            "--coverage-only",
        ])
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("dotnet runs the C# header coverage check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn java_page_explains_batch_omissions_and_scalar_alternatives() {
    // Given C batch exports, Java users can find each omission and its scalar loop alternative.
    let page =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/java/README.md")).unwrap();
    for (batch, scalar) in [
        ("value_batch", "value"),
        ("uncertainty_batch", "uncertainty"),
        ("relative_uncertainty_batch", "relativeUncertainty"),
        ("value_in_batch", "valueIn"),
        ("change_in_sigma_batch", "changeInSigma"),
    ] {
        let row = page
            .lines()
            .find(|line| line.starts_with(&format!("- `{batch}`: ")))
            .unwrap_or_else(|| panic!("Java page has no reason for {batch}"));
        assert!(row.contains(&format!("`Codata.{scalar}`")), "{row}");
        assert!(row.contains("loop") && row.contains("Java"), "{row}");
    }
}

#[test]
fn java_header_coverage_accepts_documented_batch_omissions() {
    // Given the C header, the Java coverage check requires a method or a documented reason.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (command, args) in [
        (
            "javac",
            vec![
                "--release",
                "22",
                "-Xlint:all",
                "-Werror",
                "--source-path",
                "java/src/main/java:java/src/test/java",
                "-d",
                "target/batch-java-coverage",
                "java/src/test/java/com/ricemath/constants/tests/Main.java",
            ],
        ),
        (
            "java",
            vec![
                "--enable-native-access=ALL-UNNAMED",
                "-cp",
                "target/batch-java-coverage",
                "com.ricemath.constants.tests.Main",
                "--coverage-only",
            ],
        ),
    ] {
        let output = std::process::Command::new(command)
            .args(args)
            .current_dir(root)
            .output()
            .expect("Java runs the header coverage check");
        assert!(
            output.status.success(),
            "{command}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn kotlin_batch_omissions_name_scalar_alternatives() {
    // Given Rust batch exports, Kotlin users can find why they use scalar loops instead.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let omissions = std::fs::read_to_string(root.join("kotlin/not-in-this-package.tsv")).unwrap();
    for (batch, scalar) in [
        ("value_batch", "value"),
        ("uncertainty_batch", "uncertainty"),
        ("relative_uncertainty_batch", "relativeUncertainty"),
        ("value_in_batch", "valueIn"),
        ("change_in_sigma_batch", "changeInSigma"),
    ] {
        let row = omissions
            .lines()
            .find(|line| line.starts_with(&format!("{batch}\t")))
            .unwrap_or_else(|| panic!("Kotlin has no reason for {batch}"));
        assert!(row.contains(&format!("Constants.{scalar}")), "{row}");
        assert!(row.contains("loop") && row.contains("Kotlin"), "{row}");
    }
}

#[test]
fn php_and_swift_batch_omissions_name_scalar_alternatives() {
    // Given C batch exports, scalar bindings explain their buffer API omissions to users.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for language in ["php", "swift"] {
        let omissions =
            std::fs::read_to_string(root.join(language).join("not-in-this-package.tsv")).unwrap();
        let page = std::fs::read_to_string(root.join(language).join("README.md")).unwrap();
        for batch in [
            "value_batch",
            "uncertainty_batch",
            "relative_uncertainty_batch",
            "value_in_batch",
            "change_in_sigma_batch",
        ] {
            let row = omissions
                .lines()
                .find(|line| line.starts_with(&format!("{batch}\t")))
                .unwrap_or_else(|| panic!("{language} has no reason for {batch}"));
            let (_, reason) = row.split_once('\t').unwrap();
            assert!(page.contains(batch) && page.contains(reason), "{row}");
            assert!(
                reason.contains("loop") && reason.contains("caller-owned"),
                "{row}"
            );
        }
    }
}
