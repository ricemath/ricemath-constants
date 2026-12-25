//! Each public function of the library is on docs/pages/functions.md, with units, range and errors.

const PAGE: &str = include_str!("../docs/pages/functions.md");
const SOURCES: [&str; 5] = [
    include_str!("../src/lib.rs"),
    include_str!("../src/lookup.rs"),
    include_str!("../src/named.rs"),
    include_str!("../src/years.rs"),
    include_str!("../src/uncertain.rs"),
];

fn public_functions() -> Vec<String> {
    let mut names = Vec::new();
    for src in SOURCES {
        for line in src.lines() {
            // Only top-level functions (no indent); the methods of `Measured` have their own section.
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            if let Some(rest) = rest {
                let end = rest.find(['(', '<']).unwrap();
                names.push(rest[..end].to_string());
            }
        }
    }
    names
}

#[test]
fn each_public_function_is_on_the_page_with_units_range_and_errors() {
    let names = public_functions();
    assert!(names.len() >= 40, "{} functions found", names.len());
    for name in names {
        if name.ends_with("_u") {
            // The `_u` form is described with its plain function: "`name_u()` gives a `Measured`".
            let plain = name.trim_end_matches("_u");
            assert!(
                PAGE.contains(&format!("`{name}()`")),
                "{name} is not named on the page"
            );
            assert!(PAGE.contains(&format!("## `{plain}`")), "{plain}");
            continue;
        }
        let heading = format!("## `{name}`");
        let start = PAGE
            .find(&heading)
            .unwrap_or_else(|| panic!("{name} is not on the page"));
        let section = PAGE[start + heading.len()..].split("\n## ").next().unwrap();
        for word in ["Units:", "range", "Errors:"] {
            assert!(section.contains(word), "{name}: the page has no `{word}`");
        }
    }
}
