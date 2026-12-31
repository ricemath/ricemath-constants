//! Coverage of the number forms promised by the shared index.
use std::process::Command;

#[test]
fn generated_c_number_forms_match_the_index() {
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi.py", "--check"])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .output()
        .expect("the C generator must run");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let header = include_str!("../include/ricemath_constants.h");
    assert!(header.contains("rm_constants_speed_of_light_f32("));
}
