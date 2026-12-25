"""Reference values for tests/earlier_years.rs (mpmath, 50 digits).

Usage: python3 -I tools/oracle/earlier_years.py [--check]
Reads spec/constants_2010.tsv, spec/constants_2014.tsv and spec/constants.tsv (the digits of the
documents) and writes tests/data/earlier_years.tsv. It shares no code with the crate.
Columns: kind, key, year, from_year, expected (50 digits), uncertainty.
  value rows:  kind=value, the value and the standard uncertainty of the year.
  sigma rows:  kind=sigma, (value of year - value of from_year) / uncertainty of from_year.
The exact rows that a document prints truncated (mu_0, epsilon_0, z_0) are computed from c and 4 pi 10^-7.
"""
import sys
from pathlib import Path

from mpmath import mp, mpf, nstr, pi

mp.prec = 169  # 50 decimal digits
ROOT = Path(__file__).resolve().parent.parent.parent


def table(path):
    lines = path.read_text().splitlines()
    head = lines[0].split("\t")
    rows = {r["key"]: r for r in (dict(zip(head, x.split("\t"))) for x in lines[1:])}
    c = mpf(rows["speed_of_light"]["value"])
    mu0 = 4 * pi * mpf(10) ** -7
    comp = {"mu_0": mu0, "epsilon_0": 1 / (mu0 * c * c), "z_0": mu0 * c}
    out = {}
    for k, r in rows.items():
        if r["form"] == "truncated" and k not in comp:
            continue  # a 2022 value derived from h, e, k: the oracle of the named constants has it
        v = comp[k] if r["form"] == "truncated" else mpf(r["value"])
        out[k] = (v, mpf(r["uncertainty"]))
    return out


def fmt(x):
    return nstr(x, 50, min_fixed=-30, max_fixed=30) if x != 0 else "0.0"


def build():
    t = {2010: table(ROOT / "spec" / "constants_2010.tsv"),
         2014: table(ROOT / "spec" / "constants_2014.tsv"),
         2022: table(ROOT / "spec" / "constants.tsv")}
    out = ["kind\tkey\tyear\tfrom_year\texpected\tuncertainty"]
    for year, rows in t.items():
        for k, (v, u) in rows.items():
            out.append(f"value\t{k}\t{year}\t0\t{mp.nstr(v, 50)}\t{mp.nstr(u, 50)}")
    for a, b in ((2010, 2014), (2014, 2022), (2010, 2022)):
        for k, (v0, u0) in t[a].items():
            if k in t[b] and u0 != 0:
                s = (t[b][k][0] - v0) / u0
                out.append(f"sigma\t{k}\t{b}\t{a}\t{mp.nstr(s, 50)}\t0")
    return "\n".join(out) + "\n"


def main():
    target = ROOT / "tests" / "data" / "earlier_years.tsv"
    text = build()
    if "--check" in sys.argv:
        if not target.exists() or target.read_text() != text:
            raise SystemExit("tests/data/earlier_years.tsv differs from tools/oracle/earlier_years.py output")
        print("earlier_years: tests/data/earlier_years.tsv is current")
    else:
        target.write_text(text)


main()
