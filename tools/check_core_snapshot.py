"""Check the copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder] | --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match a regular file of the folder.
A missing, extra, changed or linked file fails and is named.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def _listed(snap):
    """Return {path: sha256} from the SNAPSHOT lines."""
    listed = {}
    with open(snap, encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                listed[parts[2]] = parts[1]
    return listed


def _scan(folder):
    """Return (regular files found, problems for linked entries)."""
    found, problems = set(), []
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                problems.append(f"{rel}: linked file")
            elif os.path.isfile(full) and rel != "SNAPSHOT":
                found.add(rel)
    return found, problems


def _compare(folder, listed, found):
    """Return problems for extra, missing and changed files."""
    problems = [f"{rel}: extra file" for rel in sorted(found - set(listed))]
    for rel in sorted(listed):
        full = os.path.join(folder, rel)
        if rel not in found:
            if not os.path.islink(full):
                problems.append(f"{rel}: missing file")
        elif hashlib.sha256(Path(full).read_bytes()).hexdigest() != listed[rel]:
            problems.append(f"{rel}: changed file")
    return problems


def check(folder):
    """Return a list of problems (empty when the folder matches SNAPSHOT)."""
    snap = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snap) or not os.path.isfile(snap):
        return ["SNAPSHOT: missing or linked"]
    found, problems = _scan(folder)
    return problems + _compare(folder, _listed(snap), found)


def _change_changed(d):
    with Path(d, "src/lib.rs").open("ab") as handle:
        handle.write(b"x")


def _change_extra(d):
    Path(d, "extra.txt").write_text("x")


def _change_missing(d):
    Path(d, "src/rules.rs").unlink()


def _change_linked(d):
    Path(d, "NOTICE").unlink()
    os.symlink("LICENSE-MIT", os.path.join(d, "NOTICE"))


def self_test(folder):
    """Check that a changed, extra, missing and linked file each fail, on copies below target/."""
    base = os.path.join("target", "core_snapshot_selftest")
    if os.path.isdir(base):
        shutil.rmtree(base)
    cases = {"changed": _change_changed, "extra": _change_extra,
             "missing": _change_missing, "linked": _change_linked}
    expect = {"changed": "src/lib.rs", "extra": "extra.txt", "missing": "src/rules.rs",
              "linked": "NOTICE"}
    if check(folder):
        return ["the folder itself does not match SNAPSHOT"]
    failures = []
    for name, change in cases.items():
        copy = os.path.join(base, name)
        shutil.copytree(folder, copy, symlinks=True)
        change(copy)
        problems = check(copy)
        if not any(p.startswith(expect[name] + ":") for p in problems):
            failures.append(f"{name}: not detected")
    shutil.rmtree(base)
    return failures


def main(argv):
    """Run the check or the self test; return the exit code."""
    args = [a for a in argv if a != "--self-test"]
    folder = args[0] if args else DEFAULT
    problems = self_test(folder) if "--self-test" in argv else check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
