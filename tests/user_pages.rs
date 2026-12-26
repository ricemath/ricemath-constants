//! The user pages of the library: each has the mark that puts the library on the website, names
//! only functions that exist in the code of its language, has no text about the work on the
//! repository, and claims no install from a registry unless the package files say it is released.

use std::fs;
use std::path::{Path, PathBuf};

const MARK: &str = "<!-- user-page -->";

/// (page, folders and files with the code of the language)
const PAGES: [(&str, &[&str]); 15] = [
    ("README.md", &["src"]),
    ("docs/pages/functions.md", &["src"]),
    ("python/README.md", &["python/pyrmathconstants"]),
    ("go/README.md", &["go"]),
    ("ada/README.md", &["ada/src"]),
    ("perl/README.md", &["perl/lib"]),
    (
        "matlab/README.md",
        &[
            "matlab/+ricemath",
            "matlab/ricemath_constants_mex.c",
            "matlab/build.m",
        ],
    ),
    ("excel/README.md", &["excel/src", "excel/functions.json"]),
    ("excel-xll/README.md", &["excel-xll/src"]),
    ("r/README.md", &["r/R", "r/NAMESPACE"]),
    ("java/README.md", &["java/src/main"]),
    ("csharp/README.md", &["csharp/src"]),
    ("fortran/README.md", &["fortran/src"]),
    ("cobol/README.md", &["cobol/copy", "capi/include"]),
    (
        "wasm/js/README.md",
        &["wasm/js/index.js", "wasm/js/index.d.ts"],
    ),
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The pages of the languages that exist in this checkout.
fn pages() -> Vec<(String, String, &'static [&'static str])> {
    let mut out = Vec::new();
    for (page, code) in PAGES {
        let path = root().join(page);
        if let Ok(text) = fs::read_to_string(&path) {
            out.push((page.to_string(), text, code));
        } else {
            let folder = page.split('/').next().unwrap();
            assert!(!root().join(folder).is_dir(), "{page} is missing");
        }
    }
    out
}

fn collect(path: &Path, out: &mut String) {
    if path.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(path).unwrap().flatten().collect();
        entries.sort_by_key(fs::DirEntry::path);
        for e in entries {
            let name = e.file_name().to_string_lossy().to_string();
            if name == "target"
                || name == "node_modules"
                || Path::new(&name)
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("md"))
            {
                continue;
            }
            collect(&e.path(), out);
        }
    } else if let Ok(text) = fs::read_to_string(path) {
        out.push_str(&text);
        out.push('\n');
    }
}

fn normal(text: &str) -> String {
    text.chars()
        .filter(|c| *c != '_')
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// The names written as `name(` inside backticks, without a module prefix.
fn called_names(page: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (i, part) in page.split('`').enumerate() {
        if i % 2 == 0 {
            continue;
        }
        let Some(open) = part.find('(') else { continue };
        let head = &part[..open];
        if head.is_empty()
            || !head
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '$' | '%'))
        {
            continue;
        }
        let last = head
            .rsplit(['.', ':', '%'])
            .next()
            .unwrap()
            .trim_start_matches('$');
        if !last.is_empty() && last.chars().next().unwrap().is_ascii_alphabetic() {
            names.push(last.to_string());
        }
    }
    names
}

/// Lines of a page outside fenced blocks are not special: the whole text is checked.
fn work_text_problems(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lower = page.to_lowercase();
    for word in ["gate", "factory", "branch"] {
        let mut from = 0;
        while let Some(p) = lower[from..].find(word) {
            let at = from + p;
            let before = lower[..at].chars().next_back();
            let after = lower[at + word.len()..].chars().next();
            let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            if edge(before) && edge(after) {
                found.push(format!("the word \"{word}\""));
            }
            from = at + word.len();
        }
    }
    for text in ["/home/", "/Users/", "planned for a later release"] {
        if page.contains(text) {
            found.push(format!("\"{text}\""));
        }
    }
    // A task name: three or more segments in capital letters and digits, joined by hyphens.
    // The COBOL names `RM-...` are names of the library.
    for token in page.split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')) {
        let segments: Vec<&str> = token.split('-').collect();
        if segments.len() >= 3
            && segments.iter().all(|s| s.len() >= 2)
            && segments[0].chars().all(|c| c.is_ascii_uppercase())
            && segments[0] != "RM"
        {
            found.push(format!("the task name {token}"));
        }
    }
    found
}

fn package_files_say_released() -> bool {
    [
        "go/go.mod",
        "wasm/js/package.json",
        "ada/alire.toml",
        "python/pyproject.toml",
        "perl/META.json",
        "r/DESCRIPTION",
        "excel/package.json",
    ]
    .iter()
    .filter_map(|p| fs::read_to_string(root().join(p)).ok())
    .any(|t| t.to_lowercase().contains("released"))
}

fn registry_claims(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in page.lines() {
        let t = line.trim();
        let claim = t.starts_with("go get ")
            || t.starts_with("cargo add")
            || t.starts_with("npm install @")
            || t.starts_with("npm i @")
            || t.contains("alr with ricemath_constants`")
            || t.contains("alr with ricemath_constants.")
            || t.starts_with("pip install ricemath")
            || t.starts_with("pip install pyrmath")
            || t.starts_with("cpanm Math::")
            || t.starts_with("install.packages(\"ricemath")
            || t.contains("crates.io")
            || t.contains("PyPI")
            || t.contains("CPAN archive");
        if claim {
            found.push(t.to_string());
        }
    }
    found
}

#[test]
fn each_page_has_the_mark_alone_on_a_line() {
    let list = pages();
    assert!(list.len() >= 10, "{} pages found", list.len());
    for (name, text, _) in &list {
        assert!(text.lines().any(|l| l == MARK), "{name} has no line {MARK}");
        assert_eq!(
            text.lines().filter(|l| l.trim() == MARK).count(),
            1,
            "{name} needs the mark once, alone on its line"
        );
    }
}

#[test]
fn each_page_names_only_functions_of_its_code() {
    for (name, text, code) in pages() {
        let mut source = String::new();
        for c in code {
            collect(&root().join(c), &mut source);
        }
        assert!(!source.is_empty(), "{name}: no code found in {code:?}");
        let source = normal(&source);
        let missing: Vec<String> = called_names(&text)
            .into_iter()
            .filter(|f| !source.contains(&normal(f)))
            .collect();
        assert!(
            missing.is_empty(),
            "{name} names {missing:?}, which are not in the code of the language"
        );
    }
}

#[test]
fn no_page_has_text_about_the_work_on_the_repository() {
    for (name, text, _) in pages() {
        let found = work_text_problems(&text);
        assert!(found.is_empty(), "{name} has work text: {found:?}");
    }
}

#[test]
fn no_page_says_the_package_is_on_a_registry_when_it_is_not_released() {
    if package_files_say_released() {
        return;
    }
    for (name, text, _) in pages() {
        let found = registry_claims(&text);
        assert!(
            found.is_empty(),
            "{name} claims a registry install: {found:?}"
        );
    }
}

#[test]
fn the_checks_catch_a_bad_page() {
    assert_eq!(work_text_problems("Run the gate.").len(), 1);
    assert_eq!(
        work_text_problems("see CONSTANTS-USER-PAGES-HAVE-MARK").len(),
        1
    );
    assert_eq!(
        work_text_problems("`RM-CONSTANTS-INVALID-INPUT` is planned for a later release").len(),
        1
    );
    assert_eq!(
        work_text_problems("the aggregate navigates"),
        Vec::<String>::new()
    );
    assert_eq!(registry_claims("go get example.org/x").len(), 1);
    assert_eq!(
        called_names("use `a.b_c(x)` and `cargo build`"),
        vec!["b_c"]
    );
}

fn run_check(dir: &Path) -> (bool, String) {
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(dir.join("tools/check_pages.py"))
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn the_page_check_passes_on_the_repository() {
    let (ok, err) = run_check(&root());
    assert!(ok, "{err}");
}

#[test]
fn the_page_check_fails_for_a_page_without_the_footer() {
    let dir = std::env::temp_dir().join(format!("user_pages_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).unwrap();
    fs::create_dir_all(dir.join("docs/pages")).unwrap();
    fs::copy(
        root().join("tools/check_pages.py"),
        dir.join("tools/check_pages.py"),
    )
    .unwrap();
    for name in [
        "README.md",
        "docs/pages/functions.md",
        "docs/pages/under-construction.md",
    ] {
        let text = fs::read_to_string(root().join(name)).unwrap();
        let cut = text.find("\n---\n**[justanyone").unwrap();
        // Only README.md loses its footer.
        let keep = if name == "README.md" {
            &text[..cut]
        } else {
            &text
        };
        fs::write(dir.join(name), keep).unwrap();
    }
    let (ok, err) = run_check(&dir);
    fs::remove_dir_all(&dir).unwrap();
    assert!(!ok, "the check passed a page without the footer");
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
    assert!(!err.contains("functions.md: missing: justanyone"), "{err}");
}
