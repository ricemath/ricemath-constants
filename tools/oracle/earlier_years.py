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
from functools import lru_cache
from pathlib import Path

from mpmath import mp, mpf, pi, workprec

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


@lru_cache(maxsize=1)
def year_tables():
    """The value and uncertainty of each key for each adjustment, at 50 digits."""
    with workprec(169):
        return {2010: table(ROOT / "spec" / "constants_2010.tsv"),
                2014: table(ROOT / "spec" / "constants_2014.tsv"),
                2022: table(ROOT / "spec" / "constants.tsv")}


def sigma_change(value_from, uncertainty_from, value_to):
    """Change between two adjustments in units of the earlier standard uncertainty."""
    return (value_to - value_from) / uncertainty_from


def value_in(key, year):
    """(value, uncertainty) of a key in an adjustment, or None when this program has no row."""
    return year_tables().get(year, {}).get(key)


def current_value(key):
    """Value in the newest adjustment, or None."""
    row = value_in(key, 2022)
    return row[0] if row else None


def current_uncertainty(key):
    """Standard uncertainty in the newest adjustment, or None."""
    row = value_in(key, 2022)
    return row[1] if row else None


def current_exact(key):
    """1 when the constant is exact in the newest adjustment, else 0; None with no row."""
    return exact_of(key, 2022)


def current_measured(key):
    """(value, uncertainty) in the newest adjustment, or None."""
    return value_in(key, 2022)


def measured_of(key, year):
    """(value, uncertainty) in an adjustment, or None."""
    return value_in(key, year)


def value_of(key, year):
    """Value in an adjustment, or None."""
    row = value_in(key, year)
    return row[0] if row else None


def uncertainty_of(key, year):
    """Standard uncertainty in an adjustment, or None."""
    row = value_in(key, year)
    return row[1] if row else None


def exact_of(key, year):
    """1 when the constant is exact in the adjustment, else 0; None with no row."""
    row = value_in(key, year)
    return None if row is None else mpf(int(row[1] == 0))


def sigma_of(key, from_year, to_year):
    """Change in sigma between two adjustments, or None when a row or a non-zero uncertainty is missing."""
    a, b = value_in(key, from_year), value_in(key, to_year)
    if a is None or b is None or a[1] == 0:
        return None
    with workprec(169):
        return sigma_change(a[0], a[1], b[0])


def sigma_limit(key, from_year, to_year):
    """Absolute part of the test limit for the change in sigma: 3e-16 |value| / uncertainty."""
    a = value_in(key, from_year)
    return None if a is None or a[1] == 0 else mpf("3e-16") * abs(a[0]) / a[1]


def build():
    t = year_tables()
    out = ["kind\tkey\tyear\tfrom_year\texpected\tuncertainty"]
    for year, rows in t.items():
        for k, (v, u) in rows.items():
            out.append(f"value\t{k}\t{year}\t0\t{mp.nstr(v, 50)}\t{mp.nstr(u, 50)}")
    for a, b in ((2010, 2014), (2014, 2022), (2010, 2022)):
        for k, (v0, u0) in t[a].items():
            if k in t[b] and u0 != 0:
                s = sigma_change(v0, u0, t[b][k][0])
                out.append(f"sigma\t{k}\t{b}\t{a}\t{mp.nstr(s, 50)}\t0")
    return "\n".join(out) + "\n"


def main():
    target = ROOT / "tests" / "data" / "earlier_years.tsv"
    with workprec(169):  # 50 decimal digits
        text = build()
    if "--check" in sys.argv:
        if not target.exists() or target.read_text() != text:
            raise SystemExit("tests/data/earlier_years.tsv differs from tools/oracle/earlier_years.py output")
        print("earlier_years: tests/data/earlier_years.tsv is current")
    else:
        target.write_text(text)


if __name__ == "__main__":
    main()
