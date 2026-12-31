//! Coverage of the number forms promised by the shared index.
use std::process::Command;

#[test]
fn generated_c_number_forms_match_the_index() {
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output();
    assert!(output.is_ok(), "the C generator must run");
    let Ok(output) = output else { return };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let header = include_str!("../include/ricemath_constants.h");
    assert!(header.contains("rm_constants_speed_of_light_f32("));
}

#[test]
fn integer_and_ratio_forms_are_absent_and_conversion_refuses_invalid_inputs() {
    use ricemath_constants::ExactNumber;
    let header = include_str!("../include/ricemath_constants.h");
    assert!(!header.contains("_ratio("));
    assert!(!header.contains("_i64("));
    assert_eq!(((1_i64 << 53) + 1).to_f64(), None);
    assert_eq!((1_i64, 0_i64).to_fraction(), None);
}

#[test]
fn errors_preserve_float_outputs() {
    use ricemath_constants_capi::{
        RM_CONSTANTS_INVALID_INPUT, RM_CONSTANTS_NULL_POINTER, rm_constants_measured_in_f32,
        rm_constants_speed_of_light_f32, rm_constants_value_in_f32,
    };
    let detail = core::ptr::null_mut();
    let mut value = 1_f32;
    let mut deviation = 2_f32;
    assert_eq!(
        rm_constants_speed_of_light_f32(core::ptr::null_mut(), detail),
        RM_CONSTANTS_NULL_POINTER
    );
    assert_eq!(
        rm_constants_value_in_f32(u32::MAX, 2022, &raw mut value, detail),
        RM_CONSTANTS_INVALID_INPUT
    );
    assert_eq!(value.to_bits(), 1_f32.to_bits());
    assert_eq!(
        rm_constants_measured_in_f32(0, 0, &raw mut value, &raw mut deviation, detail),
        RM_CONSTANTS_INVALID_INPUT
    );
    assert_eq!(value.to_bits(), 1_f32.to_bits());
    assert_eq!(deviation.to_bits(), 2_f32.to_bits());
    assert_eq!(
        rm_constants_measured_in_f32(0, 2022, &raw mut value, core::ptr::null_mut(), detail),
        RM_CONSTANTS_NULL_POINTER
    );
    assert_eq!(value.to_bits(), 1_f32.to_bits());
}

#[test]
fn each_declared_form_has_an_export_or_a_documented_omission() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let result = std::fs::read_to_string(root.join("docs/number-forms.tsv"));
    assert!(result.is_ok(), "the number forms index must be readable");
    let Ok(index) = result else { return };
    let header = include_str!("../include/ricemath_constants.h");
    for row in index.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [_, name, _, f32, _, ratio, integer, _, _, reason] = fields.as_slice() else {
            assert_eq!(fields.len(), 10, "invalid index row: {row}");
            return;
        };
        for (form, suffix) in [(f32, "f32"), (ratio, "ratio"), (integer, "i64")] {
            let exported = header.contains(&format!("rm_constants_{name}_{suffix}("));
            assert_eq!(
                exported,
                *form != "-",
                "{name}_{suffix} disagrees with the index"
            );
        }
        if *ratio == "-" || *integer == "-" {
            assert!(!reason.is_empty(), "{name} needs the omission reason");
        }
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(&root)
        .output();
    assert!(output.is_ok(), "the language coverage checker must run");
    if let Ok(output) = output {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn python_and_perl_coverage_accept_only_documented_number_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let python = Command::new("python3")
        .args([
            "-m",
            "unittest",
            "discover",
            "-s",
            "python/tests",
            "-p",
            "test_pyrmathconstants.py",
            "-k",
            "TestCoverage",
        ])
        .env("PYTHONPATH", root.join("python"))
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env(
            "PYRMATHCONSTANTS_LIB",
            root.join("target/debug/libricemath_constants_capi.so"),
        )
        .current_dir(&root)
        .output()
        .expect("Python is required for binding coverage");
    assert!(
        python.status.success(),
        "{}",
        String::from_utf8_lossy(&python.stderr)
    );
    let perl = Command::new("prove")
        .args(["-Ilib", "t/01-coverage.t"])
        .env(
            "RICEMATH_CONSTANTS_LIB",
            root.join("target/debug/libricemath_constants_capi.so"),
        )
        .current_dir(root.join("perl"))
        .output()
        .expect("Perl is required for binding coverage");
    assert!(
        perl.status.success(),
        "{}{}",
        String::from_utf8_lossy(&perl.stdout),
        String::from_utf8_lossy(&perl.stderr)
    );
}
