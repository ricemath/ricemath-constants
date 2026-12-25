"""Writes docs/validation-report.json: for each function, the number of fixture cases and the largest error.

Usage: python3 -I tools/validation_report.py [--check]
It runs examples/validation_data.rs, which reads the fixtures in tests/data/ (made by tools/oracle/).
The error is relative to the 50-digit reference; it is absolute when the reference is zero.
With --check, the file must be as the tool makes it. Run twice, the tool gives the same file.
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "docs" / "validation-report.json"


def tool_env():
    """The environment for cargo: add the rustup folder to PATH when cargo is not on it."""
    env = dict(os.environ)
    if shutil.which("cargo", path=env.get("PATH")) is None:
        env["PATH"] = str(Path.home() / ".cargo" / "bin") + os.pathsep + env.get("PATH", "")
    return env


def build():
    run = subprocess.run(
        ["nice", "-n", "10", "cargo", "run", "--offline", "--locked", "-q", "-j", "2",
         "--example", "validation_data"],
        cwd=ROOT, capture_output=True, text=True, check=False, env=tool_env())
    if run.returncode != 0:
        raise SystemExit("validation report: the example failed:\n" + run.stderr)
    functions = {}
    for line in run.stdout.splitlines():
        name, cases, worst = line.split("\t")
        functions[name] = {"cases": int(cases), "largest_relative_error": float(worst)}
    report = {
        "crate": "ricemath-constants",
        "note": "Largest relative error against the 50-digit fixtures; absolute when the reference is 0.",
        "total_cases": sum(f["cases"] for f in functions.values()),
        "functions": functions,
    }
    return json.dumps(report, indent=2, sort_keys=True) + "\n"


def main():
    text = build()
    if "--check" in sys.argv:
        if not TARGET.exists() or TARGET.read_text() != text:
            raise SystemExit("docs/validation-report.json differs from tools/validation_report.py output")
        print("validation report: docs/validation-report.json is current")
    else:
        TARGET.write_text(text)


main()
