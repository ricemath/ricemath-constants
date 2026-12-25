"""The check of spec/exact.md section 2: no unexplained decimal literal in src/.

Usage: python3 -I tools/check_exact_numbers.py [root]
The code of each file in src/ is read without comments and strings, up to a line `#[cfg(test)]`.
A decimal literal passes when it is exact in binary, equals a number in a cell of a data file of
spec/ (spec/constants.tsv, spec/settings.tsv, spec/calibrations/shipped.tsv, those that exist),
ends its line with `// exact-ok: <reason>`, or is between `// exact-ok-begin: <reason>` and
`// exact-ok-end`.
"""
import re
import sys
from decimal import Decimal, InvalidOperation
from fractions import Fraction
from pathlib import Path

DATA_FILES = ("spec/constants.tsv", "spec/settings.tsv", "spec/calibrations/shipped.tsv")
LITERAL = re.compile(r"(?<![\w.])(\d[\d_]*\.\d[\d_]*(?:[eE][+-]?\d+)?|\d[\d_]*[eE][+-]?\d+)(?:f64|f32)?(?![\w.])")
TOKEN = re.compile(r'r(#+)?".*?"\1|r".*?"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*|/\*', re.DOTALL)


def blank(text):
    """Replace comments and strings by spaces and keep the line breaks."""
    out, start = [], 0
    while match := TOKEN.search(text, start):
        out.append(text[start:match.start()])
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(text):
                if text[end:end + 2] == "/*":
                    depth, end = depth + 1, end + 2
                elif text[end:end + 2] == "*/":
                    depth, end = depth - 1, end + 2
                else:
                    end += 1
        out.append(re.sub(r"[^\n]", " ", text[match.start():end]))
        start = end
    return "".join(out) + text[start:]


def source_numbers(root):
    numbers = set()
    for name in DATA_FILES:
        path = root / name
        if not path.exists():
            continue
        for line in path.read_text().splitlines():
            for cell in line.split("\t"):
                try:
                    numbers.add(float(Decimal(cell.strip())))
                except InvalidOperation:
                    pass
    return numbers


def binary_exact(text):
    fraction = Fraction(Decimal(text.replace("_", "")))
    den = fraction.denominator
    return den & (den - 1) == 0


def check(root):
    """Return a list of messages, one for each literal that stops the gate."""
    root = Path(root)
    known = source_numbers(root)
    problems = []
    for path in sorted((root / "src").rglob("*.rs")):
        raw = path.read_text().splitlines()
        code = blank(path.read_text()).splitlines()
        inside = False
        for number, (line, text) in enumerate(zip(raw, code), 1):
            if text.strip() == "#[cfg(test)]":
                break
            if "// exact-ok-begin:" in line:
                inside = True
                continue
            if "// exact-ok-end" in line:
                inside = False
                continue
            if inside or "// exact-ok:" in line:
                continue
            for match in LITERAL.finditer(text):
                literal = match.group(1)
                clean = literal.replace("_", "")
                if binary_exact(clean) or float(Decimal(clean)) in known:
                    continue
                problems.append(f"{path.relative_to(root)}:{number}: decimal literal {literal} is not exact; "
                                "use exact::ratio, a number of spec/, or the mark // exact-ok: <reason>")
    return problems


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    problems = check(root)
    if problems:
        sys.exit("\n".join(problems))
    print("check_exact_numbers: ok")


if __name__ == "__main__":
    main()
