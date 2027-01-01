"""Reference values for tests/named_constants.rs (mpmath, 50 digits).

Usage: python3 -I tools/oracle/named_constants.py [--check]
Reads spec/constants.tsv (the digits of the document) and writes tests/data/named_constants.tsv.
It shares no code with the crate. Columns: function, key, expected value (50 digits), standard uncertainty.
"""
import sys
from functools import lru_cache
from pathlib import Path

from mpmath import mp, mpf, pi

mp.prec = 169  # 50 decimal digits
ROOT = Path(__file__).resolve().parent.parent.parent
NAMED = {
    "speed_of_light": "speed_of_light", "planck": "planck", "reduced_planck": "hbar",
    "elementary_charge": "elementary_charge", "boltzmann": "boltzmann_constant",
    "avogadro": "avogadro_constant", "gas_constant": "molar_gas_constant",
    "gravitation": "newtonian_gravitation", "electron_mass": "electron_mass",
    "proton_mass": "proton_mass", "neutron_mass": "neutron_mass",
    "atomic_mass_constant": "atomic_mass_constant", "fine_structure": "fine_structure_constant",
    "vacuum_permittivity": "epsilon_0", "vacuum_permeability": "mu_0",
    "stefan_boltzmann": "stefan_boltzmann_constant", "rydberg": "rydberg_constant",
    "bohr_radius": "bohr_radius", "bohr_magneton": "bohr_magneton", "faraday": "faraday_constant",
}


@lru_cache(maxsize=1)
def reference_table():
    """Return the document rows and the 50-digit value of each key."""
    lines = (ROOT / "spec" / "constants.tsv").read_text().splitlines()
    head = lines[0].split("\t")
    t = {r[0]: dict(zip(head, r)) for r in (x.split("\t") for x in lines[1:])}
    values = {k: mpf(r["value"]) for k, r in t.items()}
    # The document prints hbar truncated; the exact value is h / (2 pi).
    h, c, e = values["planck"], values["speed_of_light"], values["elementary_charge"]
    k, na = values["boltzmann_constant"], values["avogadro_constant"]
    values["hbar"] = h / (2 * pi)
    # The same for the exact constants that the document prints rounded.
    values["molar_gas_constant"] = na * k
    values["faraday_constant"] = na * e
    values["stefan_boltzmann_constant"] = pi ** 2 / 60 * k ** 4 / (values["hbar"] ** 3 * c ** 2)
    return t, values


def named_value(function: str) -> object:
    """Value of the named function from the document digits, or None for another function."""
    _t, values = reference_table()
    return values[NAMED[function]] if function in NAMED else None


def main():
    t, values = reference_table()
    out = ["function\tkey\texpected\tuncertainty"]
    for fn, key in NAMED.items():
        out.append(f"{fn}\t{key}\t{mp.nstr(values[key], 50, strip_zeros=False)}\t"
                   f"{mp.nstr(mpf(t[key]['uncertainty']), 50, strip_zeros=False)}")
    text = "\n".join(out) + "\n"
    target = ROOT / "tests" / "data" / "named_constants.tsv"
    if "--check" in sys.argv:
        if not target.exists() or target.read_text() != text:
            sys.exit("tests/data/named_constants.tsv differs from the oracle")
    else:
        target.write_text(text)


if __name__ == "__main__":
    main()
