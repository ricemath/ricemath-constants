//! Every file that `src/` reads with `include_str!` or `include_bytes!` must be
//! listed in the `include` list of Cargo.toml, so that `cargo package` ships it.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Quoted entries of the `include = [ ... ]` list of a manifest.
fn include_entries(manifest: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let Some(start) = manifest.find("include = [") else {
        return entries;
    };
    let body = manifest.get(start..).unwrap_or("");
    let end = body.find(']').unwrap_or(body.len());
    let list = body.get(..end).unwrap_or("");
    let mut rest = list;
    while let Some(open) = rest.find('"') {
        let after = rest.get(open + 1..).unwrap_or("");
        let Some(close) = after.find('"') else {
            break;
        };
        entries.push(after.get(..close).unwrap_or("").to_string());
        rest = after.get(close + 1..).unwrap_or("");
    }
    entries
}

/// True when the include list takes the file `rel` (repository-relative, no leading slash).
fn include_takes(entries: &[String], rel: &str) -> bool {
    entries.iter().any(|entry| {
        let pattern = entry.trim_start_matches('/');
        match pattern.strip_suffix("/**") {
            Some(dir) => rel.starts_with(&format!("{dir}/")),
            None => pattern == rel,
        }
    })
}

/// Joins `file_dir` and a relative include path, resolving `.` and `..`.
fn normalise(file_dir: &Path, relative: &str) -> Option<String> {
    let mut parts: Vec<String> = file_dir
        .components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    for piece in relative.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other.to_string()),
        }
    }
    Some(parts.join("/"))
}

/// Paths named by `include_str!` / `include_bytes!` in one source text, resolved
/// against the directory of that source file.
fn included_paths(source: &str, file_dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for macro_name in ["include_str!(\"", "include_bytes!(\""] {
        let mut rest = source;
        while let Some(at) = rest.find(macro_name) {
            let after = rest.get(at + macro_name.len()..).unwrap_or("");
            if let Some(close) = after.find('"') {
                let raw = after.get(..close).unwrap_or("");
                if let Some(path) = normalise(file_dir, raw) {
                    found.push(path);
                }
            }
            rest = after;
        }
    }
    found
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = fs::read_dir(dir) else {
        return;
    };
    for entry in read.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Files under src/ that the include list does not take, given the manifest text.
fn missing_from_include(manifest: &str, root: &Path) -> Vec<String> {
    let entries = include_entries(manifest);
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    let mut missing = Vec::new();
    for file in files {
        let Ok(source) = fs::read_to_string(&file) else {
            continue;
        };
        let dir = file
            .parent()
            .unwrap_or(root)
            .strip_prefix(root)
            .unwrap_or(Path::new(""));
        for rel in included_paths(&source, dir) {
            if !include_takes(&entries, &rel) && !missing.contains(&rel) {
                missing.push(rel);
            }
        }
    }
    missing
}

#[test]
fn every_include_str_file_of_src_is_in_the_package() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let missing = missing_from_include(&manifest, root);
    assert!(
        missing.is_empty(),
        "not in the include list of Cargo.toml: {missing:?}"
    );
}

#[test]
fn removing_aliases_from_the_include_list_is_caught() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
    let broken = manifest.replace(", \"/spec/aliases.tsv\"", "");
    assert_ne!(
        broken, manifest,
        "test setup: the entry must exist in Cargo.toml"
    );
    let missing = missing_from_include(&broken, root);
    assert!(
        missing.iter().any(|m| m == "spec/aliases.tsv"),
        "missing list: {missing:?}"
    );
}

#[test]
fn normalise_resolves_parent_of_src() {
    assert_eq!(
        normalise(Path::new("src"), "../spec/aliases.tsv").as_deref(),
        Some("spec/aliases.tsv")
    );
    assert_eq!(normalise(Path::new("src"), "../../x").as_deref(), None);
}
