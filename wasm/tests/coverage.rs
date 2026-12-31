//! Each public function of the Rust crate has a WebAssembly export, a JavaScript function and a type.

use std::fs;

fn camel(name: &str) -> String {
    let mut out = String::new();
    for (i, part) in name.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut cs = part.chars();
            out.extend(cs.next().map(|c| c.to_ascii_uppercase()));
            out.push_str(cs.as_str());
        }
    }
    out
}

#[test]
fn every_public_function_has_an_export_a_javascript_function_and_a_type() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let exports = fs::read_to_string(format!("{root}/wasm/src/lib.rs")).unwrap();
    let js = fs::read_to_string(format!("{root}/wasm/js/index.js")).unwrap();
    let types = fs::read_to_string(format!("{root}/wasm/js/index.d.ts")).unwrap();
    let mut n = 0;
    for entry in fs::read_dir(format!("{root}/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let source = fs::read_to_string(path).unwrap();
        for line in source.lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            let Some(rest) = rest else { continue };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let js_name = camel(&name);
            // Named functions come from a macro: `rm_<name>` is made there from the plain name.
            let rust_export = format!("rm_{name}");
            assert!(
                exports.contains(&format!("fn {rust_export}("))
                    || exports.contains(&format!("({rust_export},"))
                    || exports.contains(&format!("{rust_export}_u,"))
                    || exports.contains(&format!("{rust_export},")),
                "no export for {name}"
            );
            assert!(
                js.contains(&format!("export const {js_name} ="))
                    || js.contains(&format!("export function {js_name}(")),
                "no JavaScript function for {name}"
            );
            assert!(
                types.contains(&format!("export function {js_name}(")),
                "no type for {name}"
            );
            n += 1;
        }
    }
    assert!(n >= 58, "{n} public functions");
}
