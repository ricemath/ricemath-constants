"""Reference values for tests/codata_relations.rs (mpmath, 50 digits).

Usage: python3 -I tools/oracle/codata_relations.py [--check]
Reads spec/constants.tsv (the digits of the document) and writes tests/data/codata_relations.tsv.
It shares no code with the crate. Columns: key, expected value (50 digits), kind, formula.
kind `exact`: the crate value must equal the expected value rounded to f64.
kind `derived`: the crate value must differ from the expected value by less than the standard
uncertainty of the crate value.
"""
import sys
from functools import lru_cache
from pathlib import Path

from mpmath import exp, findroot, mp, mpf, pi, sqrt

mp.prec = 169  # 50 decimal digits
ROOT = Path(__file__).resolve().parent.parent.parent


def table():
    lines = (ROOT / "spec" / "constants.tsv").read_text().splitlines()
    head = lines[0].split("\t")
    return {r[0]: dict(zip(head, r)) for r in (l.split("\t") for l in lines[1:])}


@lru_cache(maxsize=1)
def relations():
    """Return the defining, exact and derived groups: key -> (value, formula text)."""
    t = table()
    v = {k: mpf(r["value"]) for k, r in t.items()}
    c, h, e, k, na = (v[x] for x in ("speed_of_light", "planck", "elementary_charge",
                                     "boltzmann_constant", "avogadro_constant"))
    hbar = h / (2 * pi)
    c2 = h * c / k
    w5 = findroot(lambda x: x - 5 * (1 - exp(-x)), 4.96)
    w3 = findroot(lambda x: x - 3 * (1 - exp(-x)), 2.82)
    exact = {
        "hbar": (hbar, "h / (2 pi)"),
        "planck_ev": (h / e, "h / e"),
        "hbar_ev": (hbar / e, "hbar / e"),
        "hbar_c_mev_fm": (hbar * c / e * mpf(10) ** 9, "hbar c / e in MeV fm"),
        "e_over_hbar": (e / hbar, "e / hbar"),
        "magnetic_flux_quantum": (h / (2 * e), "h / (2 e)"),
        "conductance_quantum": (2 * e * e / h, "2 e^2 / h"),
        "inverse_conductance_quantum": (h / (2 * e * e), "h / (2 e^2)"),
        "josephson_constant": (2 * e / h, "2 e / h"),
        "von_klitzing_constant": (h / (e * e), "h / e^2"),
        "boltzmann_constant_ev_per_k": (k / e, "k / e"),
        "boltzmann_constant_over_h": (k / h, "k / h"),
        "boltzmann_constant_over_hc": (k / (h * c), "k / (h c)"),
        "molar_planck_constant": (na * h, "N_A h"),
        "molar_gas_constant": (na * k, "N_A k"),
        "faraday_constant": (na * e, "N_A e"),
        "stefan_boltzmann_constant": (pi ** 2 / 60 * k ** 4 / (hbar ** 3 * c ** 2), "(pi^2/60) k^4 / (hbar^3 c^2)"),
        "first_radiation_constant_spectral_radiance": (2 * h * c * c, "2 h c^2"),
        "first_radiation_constant": (2 * pi * h * c * c, "2 pi h c^2"),
        "second_radiation_constant": (c2, "h c / k"),
        "wien_wavelength_displacement_constant": (c2 / w5, "c2 / x, x = 5 (1 - exp(-x))"),
        "wien_frequency_displacement_constant": (w3 * c / c2, "x c / c2, x = 3 (1 - exp(-x))"),
    }
    al, me, mp_, mu0 = v["fine_structure_constant"], v["electron_mass"], v["proton_mass"], v["mu_0"]
    g = v["newtonian_gravitation"]
    re = v["classical_electron_radius"]
    derived = {
        "epsilon_0": (1 / (mu0 * c * c), "1 / (mu_0 c^2)"),
        "z_0": (mu0 * c, "mu_0 c"),
        "fine_structure_constant": (mu0 * c * e * e / (2 * h), "mu_0 c e^2 / (2 h)"),
        "inverse_fine_structure_constant": (1 / al, "1 / alpha"),
        "bohr_magneton": (e * hbar / (2 * me), "e hbar / (2 m_e)"),
        "nuclear_magneton": (e * hbar / (2 * mp_), "e hbar / (2 m_p)"),
        "bohr_radius": (hbar / (al * me * c), "hbar / (alpha m_e c)"),
        "hartree_energy": (2 * h * c * v["rydberg_constant"], "2 h c R_inf"),
        "rydberg_energy_j": (h * c * v["rydberg_constant"], "h c R_inf"),
        "rydberg_frequency": (c * v["rydberg_constant"], "c R_inf"),
        "classical_electron_radius": (al * hbar / (me * c), "alpha hbar / (m_e c)"),
        "thomson_cross_section": (8 * pi / 3 * re ** 2, "(8 pi / 3) r_e^2"),
        "electron_reduced_compton_wavelength": (hbar / (me * c), "hbar / (m_e c)"),
        "electron_compton_wavelength": (h / (me * c), "h / (m_e c)"),
        "electron_molar_mass": (na * me, "N_A m_e"),
        "proton_molar_mass": (na * mp_, "N_A m_p"),
        "electron_proton_mass_ratio": (1 / v["proton_electron_mass_ratio"], "1 / (m_p / m_e)"),
        "electron_g_factor": (-2 * (1 + v["electron_magnetic_moment_anomaly"]), "-2 (1 + a_e)"),
        "quantum_of_circulation": (pi * hbar / me, "pi hbar / m_e"),
        "quantum_of_circulation_2": (2 * pi * hbar / me, "2 pi hbar / m_e"),
        "planck_mass": (sqrt(hbar * c / g), "sqrt(hbar c / G)"),
        "planck_length": (sqrt(hbar * g / c ** 3), "sqrt(hbar G / c^3)"),
        "planck_time": (sqrt(hbar * g / c ** 5), "sqrt(hbar G / c^5)"),
        "planck_temperature": (sqrt(hbar * c ** 5 / g) / k, "sqrt(hbar c^5 / G) / k"),
        "electron_mass_energy_j": (me * c * c, "m_e c^2"),
        "proton_mass_energy_j": (mp_ * c * c, "m_p c^2"),
    }
    defining = {x: (v[x], "digits of the document") for x in (
        "speed_of_light", "planck", "elementary_charge", "boltzmann_constant", "avogadro_constant")}
    return t, defining, exact, derived


def relation_value(key: str) -> object:
    """Value of an exact or derived constant from its relation, or None for any other key."""
    _t, _defining, exact, derived = relations()
    group = exact.get(key) or derived.get(key)
    return group[0] if group else None


def relation_limit(key: str) -> object:
    """Absolute limit of the test: 0 for an exact relation, the standard uncertainty for a derived one."""
    t, _defining, _exact, derived = relations()
    return mpf(t[key]["uncertainty"]) if key in derived else mpf(0)


def main():
    t, defining, exact, derived = relations()
    lines = ["key\texpected\tkind\tformula"]
    for kind, group in (("defining", defining), ("exact", exact), ("derived", derived)):
        for key, (val, text) in group.items():
            assert key in t, key
            lines.append(f"{key}\t{mp.nstr(val, 50, strip_zeros=False)}\t{kind}\t{text}")
    out = "\n".join(lines) + "\n"
    target = ROOT / "tests" / "data" / "codata_relations.tsv"
    if "--check" in sys.argv:
        if not target.exists() or target.read_text() != out:
            sys.exit("tests/data/codata_relations.tsv differs from the oracle")
    else:
        target.write_text(out)


if __name__ == "__main__":
    main()
