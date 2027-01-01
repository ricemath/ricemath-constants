"""Generate random-check domains from the checked constant tables, without copying values."""

import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def build() -> str:
    """Return selector bounds and admissible choices from the table keys and uncertainties."""
    tables = {}
    for path in sorted((ROOT / "spec").glob("constants*.tsv")):
        with path.open(encoding="utf-8") as handle:
            tables[path.stem] = list(csv.DictReader(handle, delimiter="\t"))
    current = tables["constants"]
    older = [data for key, data in tables.items() if key != "constants"]
    years = sorted({int(match[1]) for path in (ROOT / "src").glob("table_*.rs")
                    if (match := re.fullmatch(r"table_(\d+)", path.stem))})
    common = set.intersection(*({row["key"] for row in data} for data in older))
    uncertain = set.intersection(*({row["key"] for row in data if float(row["uncertainty"]) > 0}
                                   for data in tables.values()))
    selectors = {
        "value": [], "uncertainty": [], "relative_uncertainty": [], "is_exact": [],
        "measured": [], "value_in": ["year"], "measured_in": ["year"],
        "is_exact_in": ["year"], "change_in_sigma": ["from_year", "to_year"],
    }
    lines = ["function\tinput\tlow\thigh\tkind\treason\tcheck\tchoices"]
    for name, params in selectors.items():
        keys = uncertain if name == "change_in_sigma" else common
        indices = [str(i) for i, row in enumerate(current) if not params or row["key"] in keys]
        reason = "spec/constants*.tsv keys; common adjustments for year inputs"
        lines.append(f"{name}\tc\t0\t{len(current) - 1}\tinteger\t{reason}\t\t{','.join(indices)}")
        lines.extend(f"{name}\t{param}\t{min(years)}\t{max(years)}\tinteger\t"
                     f"spec/constants*.tsv adjustment years\t\t{','.join(map(str, years))}"
                     for param in params)
    return "\n".join(lines) + "\n"



if __name__ == "__main__":
    result = build()
    target = ROOT / "tools/random_inputs.d/ranges.tsv"
    if "--check" in sys.argv:
        if target.read_text() != result:
            sys.exit("random ranges are not current")
        print("random ranges: current")
    else:
        target.write_text(result)
