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
    m = re.search(rf'^{name}\s*[:=]\s*"?([^"\n]+?)"?\s*$', text, re.MULTILINE)
    return m.group(1) if m else None


def compare(label, get, name, version, licence):
    return [f"{label} {k} is {get(k)!r}, Cargo.toml has {w!r}"
            for k, w in (("title", name), ("version", version), ("license", licence))
            if get(k) != w]


def notice_problems(notice, name, version, licence):
    out = []
    if f"{name} {version}" not in notice.splitlines()[0]:
        out.append(f"NOTICE first line does not name {name} {version}")
    if licence not in notice:
        out.append(f"NOTICE does not name the licence {licence}")
    return out


def log_problems(log, version):
    out = []
    if not re.search(rf"^## {re.escape(version)}\b", log, re.MULTILINE):
        out.append(f"CHANGELOG.md has no heading '## {version}'")
    if re.search(r"^## Unreleased", log, re.MULTILINE):
        out.append("CHANGELOG.md still has an 'Unreleased' heading")
    return out


def main():
    cargo = (ROOT / "Cargo.toml").read_text()
    name, version, licence = (field(cargo, k) for k in ("name", "version", "license"))
    if not (name and version and licence):
        sys.exit("release files: Cargo.toml has no name, version or license")
    cff = (ROOT / "CITATION.cff").read_text()
    zen = json.loads((ROOT / ".zenodo.json").read_text())
    problems = compare("CITATION.cff", lambda k: field(cff, k), name, version, licence)
    problems += compare(".zenodo.json", zen.get, name, version, licence)
    problems += notice_problems((ROOT / "NOTICE").read_text(), name, version, licence)
    problems += log_problems((ROOT / "CHANGELOG.md").read_text(), version)
    if problems:
        sys.exit("release files:\n  " + "\n  ".join(problems))
    print(f"release files: agree with Cargo.toml ({name} {version})")


main()
