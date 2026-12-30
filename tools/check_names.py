"""Check the final names and fields: the Go module path and the Ada package authors and maintainer.

Run from the repository root: python3 -I tools/check_names.py. It exits 1 when a field differs.
"""

import sys
from pathlib import Path

GO_MODULE = "ricemath.com/constants"
ADA_AUTHORS = 'authors = ["Kevin J. Rice"]'
ADA_MAINTAINERS = 'maintainers = ["Kevin J. Rice <info@ricemath.com>"]'


def main() -> int:
    """Return 0 when the fields are final, 1 when one differs."""
    problems = []
    go_mod = Path("go/go.mod").read_text(encoding="utf-8").splitlines()
    first = go_mod[0] if go_mod else ""
    if first != f"module {GO_MODULE}":
        problems.append(f"go/go.mod first line is {first!r}, want module {GO_MODULE}")
    ada = Path("ada/alire.toml").read_text(encoding="utf-8").splitlines()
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
