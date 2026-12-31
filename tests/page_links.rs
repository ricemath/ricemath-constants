//! Reading aids and call relationships on the constants reference page.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn page() -> String {
    fs::read_to_string(root().join("docs/pages/functions.md"))
        .expect("the function page exists in the checkout")
}

#[test]
fn reference_has_reading_aids_and_relationships_for_every_function() {
    // Given the reference, when read, then its introductions and every function explain the call order.
    let text = page();
    for heading in [
        "In plain words",
        "Words to know",
        "How the parts fit together",
    ] {
        assert!(text.contains(&format!("\n## {heading}\n")), "{heading}");
    }
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        assert!(text.contains(&format!("**{label}:**")), "{label}");
    }
    for section in text.split("\n## ").skip(1) {
        if !section.starts_with('`') {
            continue;
        }
        let heading = section.lines().next().expect("a section has a heading");
        let (_, fits) = section
            .split_once("**How it fits:** ")
            .unwrap_or_else(|| panic!("{heading} needs call relationships"));
        assert!(fits.contains("](#"), "{heading} needs a related function");
    }
    let (intro, _) = text
        .split_once("## Number types")
        .expect("number forms remain");
    assert!(intro.contains("https://en.wikipedia.org/wiki/"));
    assert!(intro.contains("<abbr title=\""));
}

#[test]
fn local_reading_links_have_targets_and_drawings_have_alternative_text() {
    // Given reading links, when followed, then headings and local images exist, including nonempty alt text.
    let text = page();
    let mut anchors = Vec::new();
    for line in text.lines().filter_map(|line| line.strip_prefix("## ")) {
        let anchor: String = line
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-'))
            .map(|c| {
                if c == ' ' {
                    '-'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();
        anchors.push(anchor);
    }
    for tail in text.split("](#").skip(1) {
        let anchor = tail.split(')').next().expect("link has a target");
        assert!(anchors.iter().any(|a| a == anchor), "missing #{anchor}");
    }
    let mut drawings = 0;
    for tail in text.split("![").skip(1) {
        let (alt, target) = tail.split_once("](").expect("image has alt and target");
        assert!(!alt.trim().is_empty());
        let target = target.split(')').next().expect("image target closes");
        assert!(target.starts_with("../images/"));
        assert!(root().join("docs/pages").join(target).is_file(), "{target}");
        drawings += 1;
    }
    assert!((1..=4).contains(&drawings));
}

#[test]
fn drawings_are_small_self_contained_and_accessible() {
    // Given the page drawings, when inspected, then each has a title, description and readable text without active content.
    for tail in page().split("![").skip(1) {
        let (_, target) = tail.split_once("](").expect("image has a target");
        let target = target.split(')').next().expect("image target closes");
        let svg = fs::read_to_string(root().join("docs/pages").join(target))
            .expect("the drawing is UTF-8 SVG");
        assert!(svg.len() <= 40 * 1024);
        assert!(svg.contains("<title>") && svg.contains("<desc>"));
        for banned in [
            "<script",
            "href=",
            "url(",
            "<foreignObject",
            "<!ENTITY",
            "@font-face",
        ] {
            assert!(!svg.contains(banned), "{target}: {banned}");
        }
        for token in svg.split_whitespace() {
            assert!(!token.starts_with("on"), "{target}: event attribute");
        }
        for tag in svg.split('<').filter(|tag| tag.starts_with("text ")) {
            let (_, size) = tag.split_once("font-size=\"").expect("text sets its size");
            let size: u32 = size
                .split('"')
                .next()
                .expect("size closes")
                .parse()
                .expect("font size is in pixels");
            assert!(size >= 12);
        }
        assert!(
            svg.contains("fill=\"#ffffff\""),
            "drawing has a white background"
        );
    }
}
