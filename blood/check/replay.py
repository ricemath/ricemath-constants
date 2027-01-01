"""Generate Rust reference bits and exercise the already compiled Blood gate program.

Run from the repository root after the fresh Blood check/test/lint/build steps:
python3 -I blood/check/replay.py target/blood/check-main
All transient tables stay in target/blood; this program stores no expected result.
"""

import subprocess
import sys
import time
from pathlib import Path


def main() -> None:
    """Replay intact and damaged tables, checking process status and final output."""
    executable = Path(sys.argv[1]).resolve()
    directory = Path("target/blood")
    directory.mkdir(parents=True, exist_ok=True)
    table = subprocess.run(
        ["nice", "-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2",
         "--quiet", "--example", "blood_table"],
        check=True, capture_output=True, text=True, timeout=60,
    ).stdout
    rows = table.splitlines()
    if not rows:
        raise RuntimeError("Rust emitted no cases")
    (directory / "table.tsv").write_text(table, encoding="utf-8")

    def run(label: str, text: str, valid: bool = False) -> None:
        path = directory / f"{label}.tsv"
        path.write_text(text, encoding="utf-8")
        started = time.monotonic()
        result = subprocess.run(
            [str(executable), str(path)], check=False, capture_output=True, text=True, timeout=59,
        )
        elapsed = time.monotonic() - started
        output = (result.stdout + result.stderr).splitlines()
        if valid:
            passed = result.returncode == 0 and output == [f"Compared {len(rows)} lines"]
        else:
            passed = (result.returncode != 0 and bool(output)
                      and output[-1].startswith("ERROR: the Blood functions and the table"))
        if not passed:
            raise RuntimeError(f"{label}: exit {result.returncode}: {output}")
        print(f"{label}: ok ({elapsed:.3f}s)")

    run("intact", table, valid=True)
    # Remove one case while retaining all other cases of the same function.
    run("omitted-case", "\n".join(rows[1:]) + "\n")
    run("omitted-last", "\n".join(rows[:-1]) + "\n")
    run("duplicate", table + rows[0] + "\n")
    name, argument, bits = rows[0].split("\t")
    changed = f"{name}\t{argument}\t{int(bits, 16) ^ 1:016x}"
    run("one-bit", "\n".join([changed, *rows[1:]]) + "\n")
    run("unknown", table + "unknown\t0\t0\n")
    run("absent-function", "\n".join(r for r in rows if not r.startswith("value\t")) + "\n")
    reason = next(r for r in rows if r.startswith("Error.NotFinite\t"))
    prefix, _ = reason.rsplit("\t", 1)
    run("error-reason", table.replace(reason, prefix + "\tchanged reason", 1))
    run("empty", "")
    run("malformed", table + "value\t0\n")
    # Reordering is permitted: identities, rather than table positions, establish coverage.
    run("reordered", "\n".join(reversed(rows)) + "\n", valid=True)
    print(f"Blood reference replay: {len(rows)} cases; corruption checks passed")


if __name__ == "__main__":
    main()
