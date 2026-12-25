//! The repository commits no symbolic link whose target is an absolute path.
//! A link to a folder of one computer breaks the clone of every other user.

use std::process::Command;

#[test]
fn no_committed_link_has_an_absolute_target() {
    let root = env!("CARGO_MANIFEST_DIR");
    let out = Command::new("git")
        .args(["ls-files", "-s"])
        .current_dir(root)
        .output()
        .expect("git ls-files -s runs");
    assert!(out.status.success(), "git ls-files -s failed");
    let listing = String::from_utf8(out.stdout).expect("utf-8 listing");
    let mut bad = Vec::new();
    for line in listing.lines() {
        // Format: "<mode> <object> <stage>\t<path>"
        let mode = line.split_whitespace().next().unwrap_or("");
        if mode != "120000" {
            continue;
        }
        let path = line.split('\t').nth(1).unwrap_or("").to_string();
        let blob = line.split_whitespace().nth(1).unwrap_or("");
        let target = Command::new("git")
            .args(["cat-file", "blob", blob])
            .current_dir(root)
            .output()
            .expect("git cat-file runs");
        let target = String::from_utf8_lossy(&target.stdout).trim().to_string();
        if target.starts_with('/') || target.starts_with('\\') || target.chars().nth(1) == Some(':')
        {
            bad.push(format!("{path} -> {target}"));
        }
    }
    assert!(
        bad.is_empty(),
        "committed links with absolute targets: {bad:?}"
    );
}
