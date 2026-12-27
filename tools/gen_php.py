"""Write php/src/declarations.h from the C header, or check that the file is current."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_constants.h"
OUTPUT = ROOT / "php" / "src" / "declarations.h"


def strip_comments(text: str) -> str:
    """Return the text without C comments."""
    return re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)


def macros(text: str) -> dict[str, str]:
    """Return the value of each object-like macro of the header."""
    return dict(re.findall(r"^#define\s+(\w+)\s+(\S+)\s*$", text, flags=re.MULTILINE))


def declarations(text: str) -> str:
    """Return the type and the function declarations, with no preprocessor line."""
    plain = strip_comments(text)
    values = macros(plain)
    struct = re.search(r"typedef struct \w+ \{.*?\} \w+;", plain, flags=re.DOTALL)
    functions = re.findall(r"^int32_t rm_constants_\w+\(.*?\);", plain, flags=re.MULTILINE)
    if struct is None or not functions:
        message = "the header has no struct or no function"
        raise ValueError(message)
    blocks = [struct.group(0), *functions]
    out = "\n".join(blocks) + "\n"
    for name, value in values.items():
        out = re.sub(rf"\b{name}\b", value, out)
    return out


def main(argv: list[str]) -> int:
    """Write the file, or compare it when --check is given."""
    wanted = declarations(HEADER.read_text(encoding="utf-8"))
    if "--check" in argv:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.is_file() else ""
        if current != wanted:
            sys.stderr.write("php/src/declarations.h is not current: run tools/gen_php.py\n")
            return 1
        return 0
    OUTPUT.write_text(wanted, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
