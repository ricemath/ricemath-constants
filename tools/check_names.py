"""Check the final names and fields: the Go module path and the Ada package authors and maintainer.

Run from the repository root: python3 -I tools/check_names.py. It exits 1 when a field differs.
"""

import sys
from pathlib import Path

GO_MODULE = "ricemath.com/constants"
ADA_AUTHORS = 'authors = ["Kevin J. Rice"]'
ADA_MAINTAINERS = 'maintainers = ["Kevin J. Rice <info@ricemath.com>"]'


def main() -> int:
    root = Path(".")
    problems = []
    go_mod = (root / "go" / "go.mod").read_text(encoding="utf-8").splitlines()
    if not go_mod or go_mod[0] != f"module {GO_MODULE}":
        problems.append(f"go/go.mod first line is {go_mod[0] if go_mod else ''!r}, want module {GO_MODULE}")
    ada = (root / "ada" / "alire.toml").read_text(encoding="utf-8").splitlines()
    if ADA_AUTHORS not in ada:
        problems.append(f"ada/alire.toml has no line {ADA_AUTHORS!r}")
    if ADA_MAINTAINERS not in ada:
        problems.append(f"ada/alire.toml has no line {ADA_MAINTAINERS!r}")
    for problem in problems:
        print("names: " + problem)
    if problems:
        return 1
    print("names: Go module and Ada fields are final")
    return 0


if __name__ == "__main__":
    sys.exit(main())
