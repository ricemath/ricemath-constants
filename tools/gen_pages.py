"""Write or check the language line and the footer of each user page.

gen_pages.py          rewrite the pages that no other generator writes
gen_pages.py --check  fail when a page has another language line or footer
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-constants/blob/main/"
MARK = "<!-- user-page -->"
# (name, page, anchor); the page is None for Rust, which has no anchor.
LANGUAGES = (
    ("Rust", "README.md", ""),
    ("Go", "go/README.md", "go"),
    ("Python", "python/README.md", "python"),
    ("JavaScript and TypeScript", "wasm/js/README.md", "js"),
    ("C", "docs/c-api.md", "c"),
    ("R", "r/README.md", "r"),
    ("Perl", "perl/README.md", "perl"),
    ("Java", "java/README.md", "java"),
    ("Ada", "ada/README.md", "ada"),
    ("Kotlin", "kotlin/README.md", "kotlin"),
    ("Fortran", "fortran/README.md", "fortran"),
    ("COBOL", "cobol/README.md", "cobol"),
    ("MATLAB and Octave", "matlab/README.md", "matlab"),
    ("C# and .NET", "csharp/README.md", "csharp"),
    ("Excel", "excel/README.md", "excel"),
    ("PHP", "php/README.md", "php"),
    ("Swift", "swift/README.md", "swift"),
    ("Visual Basic", "vb/README.md", "vb"),
    ("Blood", "blood/README.md", "blood"),
)
OTHER_PAGES = (
    "docs/pages/functions.md",
    "docs/pages/under-construction.md",
    "excel-xll/README.md",
)
GENERATED = ("excel/README.md", "perl/README.md")
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. "
    f"Licensed under the [MIT licence]({BASE}LICENSE-MIT) "
    f"or the [Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    f"{MARK}\n"
)


def page_of(page: str) -> str:
    """Return the page of a language: docs/<name>.md wins over <folder>/README.md."""
    folder = page.split("/", maxsplit=1)[0]
    if folder in ("perl", "ada", "matlab", "excel") and (ROOT / f"docs/{folder}.md").is_file():
        return f"docs/{folder}.md"
    return page


def language_line() -> str:
    """Return the one line of languages."""
    parts = []
    for name, page, anchor in LANGUAGES:
        real = page_of(page)
        if (ROOT / real).is_file():
            parts.append(f"[{name}]({BASE}{real})")
        else:
            under = f"{BASE}docs/pages/under-construction.md#{anchor}"
            parts.append(f"[{name} (under construction)]({under})")
    return "**Languages:** " + " | ".join(parts)


def all_pages() -> list[str]:
    """Return the names of the pages that exist."""
    names = [page_of(p) for _, p, _ in LANGUAGES] + list(OTHER_PAGES)
    return [n for n in names if (ROOT / n).is_file()]


def fixed(text: str, line: str) -> str:
    """Return the page with one language line below the title and the footer at the end."""
    lines = [
        x for x in text.split("\n") if x.strip() != MARK and not x.startswith("**Languages:**")
    ]
    body = "\n".join(lines)
    start = body.find("\n---\n**[justanyone")
    if start >= 0:
        body = body[:start]
    rows = body.split("\n")
    at = next(i for i, x in enumerate(rows) if x.startswith("# "))
    rows[at + 1:at + 1] = ["", line]
    return "\n".join(rows).rstrip("\n") + "\n\n" + FOOTER


def main() -> None:
    """Write the pages, or check them."""
    check = "--check" in sys.argv
    line = language_line()
    bad = []
    for name in all_pages():
        path = ROOT / name
        text = path.read_text(encoding="utf-8")
        if name in GENERATED or check:
            if line not in text.split("\n") or not text.endswith("\n\n" + FOOTER):
                bad.append(name)
            continue
        new = fixed(text, line)
        if new != text:
            path.write_text(new, encoding="utf-8")
    if bad:
        sys.exit("gen_pages: wrong language line or footer: " + ", ".join(bad))


main()
