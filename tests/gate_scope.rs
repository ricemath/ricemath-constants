//! The self-test of `tools/gate_scope.py`: the rules that leave out the steps of other languages.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let run = match Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    {
        Ok(run) => run,
        Err(error) => {
            eprintln!("skipped: python3 is not available: {error}");
            return;
        }
    };
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success(), "self-test failed: {text}");
    assert!(text.contains("gate_scope self-test: ok"), "{text}");
}
