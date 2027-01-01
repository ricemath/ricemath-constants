//! Random input checker contracts, exercised without Python test dependencies.
use std::path::Path;
use std::process::Command;

#[test]
fn random_checker_contracts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/random_check.py").exists() {
        assert!(!root.join("AGENTS.md").exists(), "random checker is required in the checkout");
        return;
    }
    let run = Command::new("python3")
        .args(["-I", "tools/random_check.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("python3 runs the checker contracts");
    assert!(run.status.success(), "{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
    let text = String::from_utf8_lossy(&run.stdout);
    for contract in ["fresh seeds", "repeatable", "wrong result", "retries", "missing dependencies", "header coverage", "table cells"] {
        assert!(text.contains(contract), "missing contract: {contract}: {text}");
    }
}
