//! The JavaScript number forms follow the shared inventory.

use std::{fs, path::Path};

#[test]
fn wasm_number_forms_cover_inventory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("wasm").is_dir() {
        return;
    }
    let inventory = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let js = fs::read_to_string(root.join("wasm/js/number-forms.js")).unwrap();
    let types = fs::read_to_string(root.join("wasm/js/number-forms.d.ts")).unwrap();
    let page = fs::read_to_string(root.join("wasm/js/README.md")).unwrap();
    assert!(page.contains("## Number types"));
    let mut count = 0;
    for row in inventory.lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let mut pieces = fields[1].split('_');
        let mut name = pieces.next().unwrap().to_owned();
        for piece in pieces {
            let mut chars = piece.chars();
            name.extend(chars.next().map(|ch| ch.to_ascii_uppercase()));
            name.push_str(chars.as_str());
        }
        let signature = format!("export function {name}F32(");
        assert_eq!(js.contains(&signature), fields[3] != "-", "{name}");
        assert_eq!(types.contains(&signature), fields[3] != "-", "{name}");
        assert_eq!(fields[5], "-", "new ratio form needs a binding: {name}");
        assert_eq!(fields[6], "-", "new integer form needs a binding: {name}");
        assert!(!js.contains(&format!("{name}Ratio")));
        assert!(!js.contains(&format!("{name}Integer")));
        count += usize::from(fields[3] != "-");
    }
    assert!(count > 0);
    assert_eq!(js.matches("export function ").count(), count);
    assert_eq!(types.matches("export function ").count(), count);
}
