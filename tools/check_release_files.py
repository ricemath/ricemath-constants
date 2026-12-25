"""Gate check: CHANGELOG.md, CITATION.cff, .zenodo.json and NOTICE agree with Cargo.toml.

Usage: python3 -I tools/check_release_files.py
Compares the package name, the version and the licence. Reads files only.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def field(text, name):
    m = re.search(rf'^{name}\s*[:=]\s*"?([^"\n]+?)"?\s*$', text, re.M)
    return m.group(1) if m else None


def main():
    cargo = (ROOT / "Cargo.toml").read_text()
    name, version, licence = (field(cargo, k) for k in ("name", "version", "license"))
    problems = []
    if not (name and version and licence):
        sys.exit("release files: Cargo.toml has no name, version or license")
    cff = (ROOT / "CITATION.cff").read_text()
    for key, want in (("title", name), ("version", version), ("license", licence)):
        if field(cff, key) != want:
            problems.append(f"CITATION.cff {key} is {field(cff, key)!r}, Cargo.toml has {want!r}")
    zen = json.loads((ROOT / ".zenodo.json").read_text())
    for key, want in (("title", name), ("version", version), ("license", licence)):
        if zen.get(key) != want:
            problems.append(f".zenodo.json {key} is {zen.get(key)!r}, Cargo.toml has {want!r}")
    notice = (ROOT / "NOTICE").read_text()
    if f"{name} {version}" not in notice.splitlines()[0]:
        problems.append(f"NOTICE first line does not name {name} {version}")
    if licence not in notice:
        problems.append(f"NOTICE does not name the licence {licence}")
    log = (ROOT / "CHANGELOG.md").read_text()
    if not re.search(rf"^## {re.escape(version)}\b", log, re.M):
        problems.append(f"CHANGELOG.md has no heading '## {version}'")
    if re.search(r"^## Unreleased", log, re.M):
        problems.append("CHANGELOG.md still has an 'Unreleased' heading")
    if problems:
        sys.exit("release files:\n  " + "\n  ".join(problems))
    print(f"release files: agree with Cargo.toml ({name} {version})")


main()
