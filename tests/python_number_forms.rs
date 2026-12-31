//! The generated Python forms must match the shared number-form metadata.

use std::process::Command;

#[test]
fn python_number_forms_are_current() {
    let page = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/python/README.md"))
        .expect("read the Python package page");
    assert!(page.contains("## Number types"));
    let output = Command::new("python3")
        .args(["-I", "tools/gen_python.py", "--check"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the Python number-form generator");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
