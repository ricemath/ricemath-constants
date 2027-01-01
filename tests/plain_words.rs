//! Plain descriptions stay short and the checker is part of the gate.

use std::path::Path;
use std::process::Command;

#[test]
fn named_functions_have_short_distinct_plain_texts() {
    // Given the two function pages, when their descriptions are read, then each has short plain text.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/plain-words/part-1.md"))
        .expect("the plain descriptions exist");
    let mut texts = Vec::new();
    for name in ["relative_uncertainty", "change_in_sigma"] {
        let heading = format!("### {name}\n\n**In plain words:** ");
        let text = page
            .split_once(&heading)
            .expect("each named function has a labelled section")
            .1
            .lines()
            .next()
            .expect("each description has a paragraph");
        assert!(text.starts_with("Tells ") || text.starts_with("Gives "));
        assert!(text.split_whitespace().count() <= 45);
        assert_eq!(text.matches('.').count(), 2);
        assert!(
            text.chars()
                .all(|c| c.is_ascii_alphabetic() || " ,.'-".contains(c))
        );
        assert!(!texts.contains(&text));
        texts.push(text);
    }
}

#[test]
fn checker_rejects_bad_texts_and_accepts_the_pages() {
    // Given the checker self-test cases and pages, when checked, then all cases and pages pass.
    let output = Command::new("python3")
        .args(["-I", "tools/check_plain_words.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs the plain words checker");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn gate_part_runs_the_plain_words_checker() {
    // Given a gate part, when inspected, then it invokes the plain words checker.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let part = std::fs::read_to_string(root.join("tools/gate.d/96-plain-words.sh"))
        .expect("the plain words gate part exists");
    assert!(
        part.lines()
            .any(|line| line == "python3 -I tools/check_plain_words.py")
    );
}
