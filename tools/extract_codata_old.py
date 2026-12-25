"""Read the table of values of the CODATA 2014 or 2010 document and write spec/constants_<year>.tsv.

Usage: python3 -I tools/extract_codata_old.py 2014|2010
The text comes from `pdftotext -layout docs/sources/arxiv-<id>.pdf`. Each row below names an anchor
and a key of spec/constants.tsv; the numbers are read from the document text only. A row is checked
three times: the relative uncertainty of the document must agree with uncertainty / value, the unit
must be the unit of the same key in spec/constants.tsv, and the value must lie within 10 % of the
2022 value (so a row that names another quantity stops the run).
"""
import re
import subprocess
import sys
from decimal import Decimal
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import extract_codata as ex  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
SOURCES = {"2014": ("1507.07956", "II"), "2010": ("1203.5425", "XLI")}

# anchor|key ; an empty anchor means the next value row ; key __skip reads a row and drops it.
ROWS = """\
speed of light in vacuum|speed_of_light
12.566 370 614|mu_0
electric constant|epsilon_0
characteristic impedance|z_0
Newtonian constant of gravitation|newtonian_gravitation
|newtonian_gravitation_over_hbar_c
Planck constant|planck
|planck_ev
h/2π|hbar
|hbar_ev
|hbar_c_mev_fm
Planck mass|planck_mass
|planck_mass_energy_gev
Planck temperature|planck_temperature
Planck length|planck_length
Planck time|planck_time
elementary charge|elementary_charge
e/h|__skip
magnetic flux quantum|magnetic_flux_quantum
conductance quantum|conductance_quantum
inverse of conductance quantum|inverse_conductance_quantum
Josephson constant|josephson_constant
von Klitzing constant|von_klitzing_constant
Bohr magneton|bohr_magneton
|bohr_magneton_ev_per_t
|bohr_magneton_over_h
|bohr_magneton_over_hc
|bohr_magneton_over_k
nuclear magneton|nuclear_magneton
|nuclear_magneton_ev_per_t
|nuclear_magneton_over_h
|nuclear_magneton_over_hc
|nuclear_magneton_over_k
fine-structure constant|fine_structure_constant
inverse fine-structure constant|inverse_fine_structure_constant
Rydberg constant|rydberg_constant
|rydberg_frequency
|rydberg_energy_j
|rydberg_energy_ev
Bohr radius|bohr_radius
Hartree energy|hartree_energy
|hartree_energy_ev
quantum of circulation|quantum_of_circulation
|quantum_of_circulation_2
Fermi coupling constant|fermi_coupling_constant
sin2 θW = s2W|weak_mixing_angle
electron mass|electron_mass
|electron_mass_u
|electron_mass_energy_j
|electron_mass_energy_mev
electron-muon mass ratio|electron_muon_mass_ratio
electron-tau mass ratio|electron_tau_mass_ratio
electron-proton mass ratio|electron_proton_mass_ratio
electron-neutron mass ratio|electron_neutron_mass_ratio
electron-deuteron mass ratio|electron_deuteron_mass_ratio
electron-triton mass ratio|electron_triton_mass_ratio
electron-helion mass ratio|electron_helion_mass_ratio
electron to alpha particle mass ratio|electron_alpha_mass_ratio
electron charge to mass quotient|electron_charge_to_mass_quotient
electron molar mass|electron_molar_mass
Compton wavelength h/me c|electron_compton_wavelength
λC /2π = αa0|electron_reduced_compton_wavelength
classical electron radius|classical_electron_radius
Thomson cross section|thomson_cross_section
electron magnetic moment|electron_magnetic_moment
|electron_magnetic_moment_to_bohr_magneton
|electron_magnetic_moment_to_nuclear_magneton
ae  |electron_magnetic_moment_anomaly
electron g-factor|electron_g_factor
muon mass|muon_mass
|muon_mass_u
|muon_mass_energy_j
|muon_mass_energy_mev
muon-electron mass ratio|muon_electron_mass_ratio
muon-tau mass ratio|muon_tau_mass_ratio
muon-proton mass ratio|muon_proton_mass_ratio
muon-neutron mass ratio|muon_neutron_mass_ratio
muon molar mass|muon_molar_mass
tau mass|tau_mass
|tau_mass_u
|tau_mass_energy_j
|tau_mass_energy_mev
tau-electron mass ratio|tau_electron_mass_ratio
tau-muon mass ratio|tau_muon_mass_ratio
tau-proton mass ratio|tau_proton_mass_ratio
tau-neutron mass ratio|tau_neutron_mass_ratio
proton mass|proton_mass
|proton_mass_u
|proton_mass_energy_j
|proton_mass_energy_mev
proton-electron mass ratio|proton_electron_mass_ratio
proton-muon mass ratio|proton_muon_mass_ratio
proton-tau mass ratio|proton_tau_mass_ratio
proton-neutron mass ratio|proton_neutron_mass_ratio
proton charge to mass quotient|proton_charge_to_mass_quotient
proton molar mass|proton_molar_mass
proton rms charge radius|proton_rms_charge_radius
proton magnetic moment|proton_magnetic_moment
|proton_magnetic_moment_to_bohr_magneton
|proton_magnetic_moment_to_nuclear_magneton
proton g-factor|proton_g_factor
neutron mass|neutron_mass
|neutron_mass_u
|neutron_mass_energy_j
|neutron_mass_energy_mev
neutron-electron mass ratio|neutron_electron_mass_ratio
neutron-muon mass ratio|neutron_muon_mass_ratio
neutron-tau mass ratio|neutron_tau_mass_ratio
neutron-proton mass ratio|neutron_proton_mass_ratio
neutron molar mass|neutron_molar_mass
neutron magnetic moment|neutron_magnetic_moment
|neutron_magnetic_moment_to_bohr_magneton
|neutron_magnetic_moment_to_nuclear_magneton
neutron g-factor|neutron_g_factor
deuteron mass|deuteron_mass
|deuteron_mass_u
|deuteron_mass_energy_j
|deuteron_mass_energy_mev
deuteron-electron mass ratio|deuteron_electron_mass_ratio
deuteron-proton mass ratio|deuteron_proton_mass_ratio
deuteron molar mass|deuteron_molar_mass
deuteron rms charge radius|deuteron_rms_charge_radius
deuteron magnetic moment|deuteron_magnetic_moment
|deuteron_magnetic_moment_to_bohr_magneton
|deuteron_magnetic_moment_to_nuclear_magneton
triton mass|triton_mass
|triton_mass_u
|triton_mass_energy_j
|triton_mass_energy_mev
triton-electron mass ratio|triton_electron_mass_ratio
triton-proton mass ratio|triton_proton_mass_ratio
triton molar mass|triton_molar_mass
helion mass|helion_mass
|helion_mass_u
|helion_mass_energy_j
|helion_mass_energy_mev
helion-electron mass ratio|helion_electron_mass_ratio
helion-proton mass ratio|helion_proton_mass_ratio
helion molar mass|helion_molar_mass
alpha particle mass|alpha_particle_mass
|alpha_particle_mass_u
|alpha_particle_mass_energy_j
|alpha_particle_mass_energy_mev
alpha particle to electron mass ratio|alpha_particle_electron_mass_ratio
alpha particle to proton mass ratio|alpha_particle_proton_mass_ratio
alpha particle molar mass|alpha_particle_molar_mass
Avogadro constant|avogadro_constant
m(12 C) = 1 u|atomic_mass_constant
|atomic_mass_constant_energy_j
|atomic_mass_constant_energy_mev
Faraday constant|faraday_constant
molar Planck constant|molar_planck_constant
|__skip
molar gas constant|molar_gas_constant
Boltzmann constant|boltzmann_constant
|boltzmann_constant_ev_per_k
|boltzmann_constant_over_h
|boltzmann_constant_over_hc
(π2 /60)k4|stefan_boltzmann_constant
first radiation constant 2π|first_radiation_constant
first radiation constant for spectral radiance|first_radiation_constant_spectral_radiance
second radiation constant|second_radiation_constant
b = λmax T|wien_wavelength_displacement_constant
b′ = νmax /T|wien_frequency_displacement_constant
""".splitlines()


# Keys whose unit the old documents write as J s or eV s, for the same quantity as J Hz-1 or eV Hz-1.
ALIASES = {"planck": "Js", "planck_ev": "eVs", "molar_planck_constant": "Jsmol-1",
           "boltzmann_constant_over_hc": "mK"}  # the 2010 text prints the exponents -1 on a line above


def load_2022():
    lines = (ROOT / "spec" / "constants.tsv").read_text().splitlines()
    head = lines[0].split("\t")
    return {r["key"]: r for r in (dict(zip(head, ln.split("\t"))) for ln in lines[1:])}


def clean(text):
    text = text.replace("ﬁ", "fi").replace("ﬂ", "fl")
    text = re.sub(r"(\d)\.\.\.", r"\1 . . .", text)
    text = re.sub(r"(\d) (kg mol−1)", r"\1  \2", text)
    text = re.sub(r"^\s*−\d+(?:\s+−\d+)+\s*$", "", text, flags=re.M)  # a line of unit exponents only
    text = re.sub(r"(K−1) (\d\.\d × 10−\d+)[ ]*$", r"\1  \2", text, flags=re.M)
    return "\n".join(re.sub(r"^(\s*)= ", r"\1", ln) for ln in text.splitlines())


def main():
    year = sys.argv[1]
    ident, table = SOURCES[year]
    text = subprocess.run(["pdftotext", "-layout", f"docs/sources/arxiv-{ident}.pdf", "-"],
                          capture_output=True, text=True, check=True).stdout
    lines = clean(text).splitlines()
    marker = next(i for i, ln in enumerate(lines) if f"based on the {year} adjustment." in ln)
    start = next(i for i, ln in enumerate(lines) if i > marker and ln.strip() == "UNIVERSAL")
    end = next(i for i, ln in enumerate(lines) if i > start and "Wien displacement law constants" in ln) + 4
    ref = load_2022()
    pos, out, lost, blocked = start, [], [], False
    for row in ROWS:
        anchor, key = row.split("|")[:2]
        if anchor == "" and blocked:
            lost.append(key)
            continue
        found = ex.find_row(lines, anchor, pos, end)
        if found is None:
            lost.append(key)
            blocked = True
            print("NOT FOUND", key, file=sys.stderr)
            continue
        blocked = False
        pos = found
        if key == "__skip":
            continue
        cell, unit, ur = ex.full_cell(lines, found, key)
        mant, paren, trunc, exp = ex.decode(cell)
        base = ref[key]
        unit = ex.norm_unit(unit) or "1"
        if key in ALIASES and unit.replace(" ", "") == ALIASES[key]:
            unit = base["unit"]
        if unit.replace(" ", "") != base["unit"].replace(" ", ""):
            sys.exit(f"{key}: unit {unit!r} differs from {base['unit']!r}")
        value = f"{mant}e{exp}"
        old, new = Decimal(base["value"]), Decimal(value)
        if (old == 0) != (new == 0) or (old != 0 and not Decimal("0.9") < new / old < Decimal("1.1")):
            sys.exit(f"{key}: value {value} is not near the 2022 value {base['value']}")
        out.append((key, base["name"], value, ex.uncertainty_text(key, mant, paren, exp, ur),
                    base["unit"], table, "truncated" if trunc else "digits"))
    header = "key\tname\tvalue\tuncertainty\tunit\ttable\tform\n"
    Path(f"spec/constants_{year}.tsv").write_text(header + "".join("\t".join(r) + "\n" for r in out))
    print(year, len(out), "rows;", len(lost), "not read:", " ".join(lost))


main()
