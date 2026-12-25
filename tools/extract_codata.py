"""Read Table XXXIII of the CODATA 2022 document and write spec/constants.tsv.

Usage: python3 -I tools/extract_codata.py [text-file]
The text comes from `pdftotext -layout docs/sources/arxiv-2409.03787.pdf`. Each row of the
curated list below names a key and an anchor; the numbers are read from the document text only.
A row is checked a second time: the relative uncertainty of the document must agree with
uncertainty / value (so a misread digit stops the run).
"""
import re
import subprocess
import sys
from decimal import Decimal
from pathlib import Path

MINUS = "−"
NUM = (r"[−\d][\d ]*(?:\.[\d ]*\d)?(?:\(\d+\))?(?: \. \. \.)?"
       r"(?: × 10[−\d]*)?")
CELL = re.compile(r"^(" + NUM + r")(?: (Hz|J|eV|m|\[m−1\]a))?$")

# anchor|key|name ; an empty anchor means the next value row. A fourth field is a unit override.
ROWS = """\
speed of light in vacuum|speed_of_light|speed of light in vacuum
vacuum magnetic permeability|mu_0|vacuum magnetic permeability
|mu_0_over_4pi_1e7|mu_0 / (4 pi x 10^-7)
vacuum electric permittivity|epsilon_0|vacuum electric permittivity
characteristic impedance|z_0|characteristic impedance of vacuum
Newtonian constant|newtonian_gravitation|Newtonian constant of gravitation
|newtonian_gravitation_over_hbar_c|G / (hbar c)|(GeV/c2)-2
Planck constant|planck|Planck constant
|planck_ev|Planck constant in eV Hz-1
|hbar|reduced Planck constant
|hbar_ev|reduced Planck constant in eV s
|hbar_c_mev_fm|hbar c in MeV fm
Planck mass|planck_mass|Planck mass
|planck_mass_energy_gev|Planck mass energy equivalent in GeV
Planck temperature|planck_temperature|Planck temperature
Planck length|planck_length|Planck length
Planck time|planck_time|Planck time
elementary charge|elementary_charge|elementary charge
|e_over_hbar|e / hbar
magnetic flux quantum|magnetic_flux_quantum|magnetic flux quantum
conductance quantum|conductance_quantum|conductance quantum
inverse of conductance quantum|inverse_conductance_quantum|inverse of conductance quantum
Josephson constant|josephson_constant|Josephson constant
von Klitzing constant|von_klitzing_constant|von Klitzing constant
Bohr magneton|bohr_magneton|Bohr magneton
|bohr_magneton_ev_per_t|Bohr magneton in eV T-1
|bohr_magneton_over_h|Bohr magneton / h
|bohr_magneton_over_hc|Bohr magneton / hc
|bohr_magneton_over_k|Bohr magneton / k
nuclear magneton|nuclear_magneton|nuclear magneton
|nuclear_magneton_ev_per_t|nuclear magneton in eV T-1
|nuclear_magneton_over_h|nuclear magneton / h
|nuclear_magneton_over_hc|nuclear magneton / hc
|nuclear_magneton_over_k|nuclear magneton / k
fine-structure constant|fine_structure_constant|fine-structure constant
inverse fine-structure constant|inverse_fine_structure_constant|inverse fine-structure constant
Rydberg frequency|rydberg_frequency|Rydberg frequency c R_inf
|rydberg_energy_j|Rydberg energy h c R_inf in J
|rydberg_energy_ev|Rydberg energy h c R_inf in eV
Rydberg constant|rydberg_constant|Rydberg constant
a0  |bohr_radius|Bohr radius
Hartree energy|hartree_energy|Hartree energy
|hartree_energy_ev|Hartree energy in eV
quantum of circulation|quantum_of_circulation|quantum of circulation pi hbar / me
|quantum_of_circulation_2|quantum of circulation 2 pi hbar / me
Fermi coupling constant|fermi_coupling_constant|Fermi coupling constant G_F / (hbar c)^3
sin2 θW  |weak_mixing_angle|weak mixing angle sin^2 theta_W
electron mass|electron_mass|electron mass
|electron_mass_u|electron mass in u
|electron_mass_energy_j|electron mass energy equivalent in J
|electron_mass_energy_mev|electron mass energy equivalent in MeV
electron-muon mass ratio|electron_muon_mass_ratio|electron-muon mass ratio
electron-tau mass ratio|electron_tau_mass_ratio|electron-tau mass ratio
electron-proton mass ratio|electron_proton_mass_ratio|electron-proton mass ratio
electron-neutron mass ratio|electron_neutron_mass_ratio|electron-neutron mass ratio
electron-deuteron mass ratio|electron_deuteron_mass_ratio|electron-deuteron mass ratio
electron-triton mass ratio|electron_triton_mass_ratio|electron-triton mass ratio
electron-helion mass ratio|electron_helion_mass_ratio|electron-helion mass ratio
electron to alpha particle mass ratio|electron_alpha_mass_ratio|electron to alpha particle mass ratio
electron charge to mass quotient|electron_charge_to_mass_quotient|electron charge to mass quotient
electron molar mass|electron_molar_mass|electron molar mass
reduced Compton wavelength h̄/me c|electron_reduced_compton_wavelength|electron reduced Compton wavelength
   Compton wavelength|electron_compton_wavelength|electron Compton wavelength
classical electron radius|classical_electron_radius|classical electron radius
Thomson cross section|thomson_cross_section|Thomson cross section
electron magnetic moment|electron_magnetic_moment|electron magnetic moment
|electron_magnetic_moment_to_bohr_magneton|electron magnetic moment to Bohr magneton ratio
|electron_magnetic_moment_to_nuclear_magneton|electron magnetic moment to nuclear magneton ratio
ae  |electron_magnetic_moment_anomaly|electron magnetic-moment anomaly
electron g-factor|electron_g_factor|electron g-factor
electron-muon magnetic-moment ratio|electron_muon_magnetic_moment_ratio|electron-muon magnetic-moment ratio
electron-proton magnetic-moment ratio|electron_proton_magnetic_moment_ratio|electron-proton magnetic-moment ratio
µe /µ′p|electron_shielded_proton_magnetic_moment_ratio|electron to shielded proton magnetic-moment ratio
electron-neutron magnetic-moment ratio|electron_neutron_magnetic_moment_ratio|electron-neutron magnetic-moment ratio
electron-deuteron magnetic-moment ratio|electron_deuteron_magnetic_moment_ratio|electron-deuteron magnetic-moment ratio
µe /µh (3 He)|electron_bound_helion_magnetic_moment_ratio|electron to bound helion magnetic-moment ratio
electron gyromagnetic ratio|electron_gyromagnetic_ratio|electron gyromagnetic ratio|s-1 T-1
|electron_gyromagnetic_ratio_mhz|electron gyromagnetic ratio in MHz T-1
muon mass|muon_mass|muon mass
|muon_mass_u|muon mass in u
|muon_mass_energy_j|muon mass energy equivalent in J
|muon_mass_energy_mev|muon mass energy equivalent in MeV
muon-electron mass ratio|muon_electron_mass_ratio|muon-electron mass ratio
muon-tau mass ratio|muon_tau_mass_ratio|muon-tau mass ratio
muon-proton mass ratio|muon_proton_mass_ratio|muon-proton mass ratio
muon-neutron mass ratio|muon_neutron_mass_ratio|muon-neutron mass ratio
muon molar mass|muon_molar_mass|muon molar mass
reduced muon Compton wavelength|muon_reduced_compton_wavelength|muon reduced Compton wavelength
   muon Compton wavelength|muon_compton_wavelength|muon Compton wavelength
muon magnetic moment|muon_magnetic_moment|muon magnetic moment
|muon_magnetic_moment_to_bohr_magneton|muon magnetic moment to Bohr magneton ratio
|muon_magnetic_moment_to_nuclear_magneton|muon magnetic moment to nuclear magneton ratio
aµ  |muon_magnetic_moment_anomaly|muon magnetic-moment anomaly
muon g-factor|muon_g_factor|muon g-factor
muon-proton magnetic-moment ratio|muon_proton_magnetic_moment_ratio|muon-proton magnetic-moment ratio
tau mass|tau_mass|tau mass
|tau_mass_u|tau mass in u
|tau_mass_energy_j|tau mass energy equivalent in J
|tau_mass_energy_mev|tau mass energy equivalent in MeV
tau-electron mass ratio|tau_electron_mass_ratio|tau-electron mass ratio
tau-muon mass ratio|tau_muon_mass_ratio|tau-muon mass ratio
tau-proton mass ratio|tau_proton_mass_ratio|tau-proton mass ratio
tau-neutron mass ratio|tau_neutron_mass_ratio|tau-neutron mass ratio
tau molar mass|tau_molar_mass|tau molar mass
reduced tau Compton wavelength|tau_reduced_compton_wavelength|tau reduced Compton wavelength
   tau Compton wavelength|tau_compton_wavelength|tau Compton wavelength
proton mass|proton_mass|proton mass
|proton_mass_u|proton mass in u
|proton_mass_energy_j|proton mass energy equivalent in J
|proton_mass_energy_mev|proton mass energy equivalent in MeV
proton-electron mass ratio|proton_electron_mass_ratio|proton-electron mass ratio
proton-muon mass ratio|proton_muon_mass_ratio|proton-muon mass ratio
proton-tau mass ratio|proton_tau_mass_ratio|proton-tau mass ratio
proton-neutron mass ratio|proton_neutron_mass_ratio|proton-neutron mass ratio
proton charge to mass quotient|proton_charge_to_mass_quotient|proton charge to mass quotient
proton molar mass|proton_molar_mass|proton molar mass
reduced proton Compton wavelength|proton_reduced_compton_wavelength|proton reduced Compton wavelength
   proton Compton wavelength|proton_compton_wavelength|proton Compton wavelength
proton rms charge radius|proton_rms_charge_radius|proton rms charge radius
proton magnetic moment|proton_magnetic_moment|proton magnetic moment
|proton_magnetic_moment_to_bohr_magneton|proton magnetic moment to Bohr magneton ratio
|proton_magnetic_moment_to_nuclear_magneton|proton magnetic moment to nuclear magneton ratio
proton g-factor|proton_g_factor|proton g-factor
proton-neutron magnetic-moment ratio|proton_neutron_magnetic_moment_ratio|proton-neutron magnetic-moment ratio
µ′p  |shielded_proton_magnetic_moment|shielded proton magnetic moment
µ′p /µB|shielded_proton_magnetic_moment_to_bohr_magneton|shielded proton magnetic moment to Bohr magneton ratio
µ′p /µN|shielded_proton_magnetic_moment_to_nuclear_magneton|shielded proton magnetic moment to nuclear magneton ratio
σp′|proton_magnetic_shielding_correction|proton magnetic shielding correction
proton gyromagnetic ratio|proton_gyromagnetic_ratio|proton gyromagnetic ratio|s-1 T-1
|proton_gyromagnetic_ratio_mhz|proton gyromagnetic ratio in MHz T-1
γp′  |shielded_proton_gyromagnetic_ratio|shielded proton gyromagnetic ratio|s-1 T-1
|shielded_proton_gyromagnetic_ratio_mhz|shielded proton gyromagnetic ratio in MHz T-1
neutron mass|neutron_mass|neutron mass
|neutron_mass_u|neutron mass in u
|neutron_mass_energy_j|neutron mass energy equivalent in J
|neutron_mass_energy_mev|neutron mass energy equivalent in MeV
neutron-electron mass ratio|neutron_electron_mass_ratio|neutron-electron mass ratio
neutron-muon mass ratio|neutron_muon_mass_ratio|neutron-muon mass ratio
neutron-tau mass ratio|neutron_tau_mass_ratio|neutron-tau mass ratio
neutron-proton mass ratio|neutron_proton_mass_ratio|neutron-proton mass ratio
neutron-proton mass difference|neutron_proton_mass_difference|neutron-proton mass difference
|neutron_proton_mass_difference_u|neutron-proton mass difference in u
|neutron_proton_mass_difference_energy_j|neutron-proton mass difference energy equivalent in J
|neutron_proton_mass_difference_energy_mev|neutron-proton mass difference energy equivalent in MeV
neutron molar mass|neutron_molar_mass|neutron molar mass
reduced neutron Compton wavelength|neutron_reduced_compton_wavelength|neutron reduced Compton wavelength
   neutron Compton wavelength|neutron_compton_wavelength|neutron Compton wavelength
neutron magnetic moment|neutron_magnetic_moment|neutron magnetic moment
|neutron_magnetic_moment_to_bohr_magneton|neutron magnetic moment to Bohr magneton ratio
|neutron_magnetic_moment_to_nuclear_magneton|neutron magnetic moment to nuclear magneton ratio
neutron g-factor|neutron_g_factor|neutron g-factor
neutron-electron magnetic-moment ratio|neutron_electron_magnetic_moment_ratio|neutron-electron magnetic-moment ratio
neutron-proton magnetic-moment ratio|neutron_proton_magnetic_moment_ratio|neutron-proton magnetic-moment ratio
µn /µ′p|neutron_shielded_proton_magnetic_moment_ratio|neutron to shielded proton magnetic-moment ratio
neutron gyromagnetic ratio|neutron_gyromagnetic_ratio|neutron gyromagnetic ratio|s-1 T-1
|neutron_gyromagnetic_ratio_mhz|neutron gyromagnetic ratio in MHz T-1
deuteron mass|deuteron_mass|deuteron mass
|deuteron_mass_u|deuteron mass in u
|deuteron_mass_energy_j|deuteron mass energy equivalent in J
|deuteron_mass_energy_mev|deuteron mass energy equivalent in MeV
deuteron-electron mass ratio|deuteron_electron_mass_ratio|deuteron-electron mass ratio
deuteron-proton mass ratio|deuteron_proton_mass_ratio|deuteron-proton mass ratio
deuteron molar mass|deuteron_molar_mass|deuteron molar mass
deuteron rms charge radius|deuteron_rms_charge_radius|deuteron rms charge radius
deuteron magnetic moment|deuteron_magnetic_moment|deuteron magnetic moment
|deuteron_magnetic_moment_to_bohr_magneton|deuteron magnetic moment to Bohr magneton ratio
|deuteron_magnetic_moment_to_nuclear_magneton|deuteron magnetic moment to nuclear magneton ratio
deuteron g-factor|deuteron_g_factor|deuteron g-factor
deuteron-electron magnetic-moment ratio|deuteron_electron_magnetic_moment_ratio|deuteron-electron magnetic-moment ratio
deuteron-proton magnetic-moment ratio|deuteron_proton_magnetic_moment_ratio|deuteron-proton magnetic-moment ratio
deuteron-neutron magnetic-moment ratio|deuteron_neutron_magnetic_moment_ratio|deuteron-neutron magnetic-moment ratio
triton mass|triton_mass|triton mass
|triton_mass_u|triton mass in u
|triton_mass_energy_j|triton mass energy equivalent in J
|triton_mass_energy_mev|triton mass energy equivalent in MeV
triton-electron mass ratio|triton_electron_mass_ratio|triton-electron mass ratio
triton-proton mass ratio|triton_proton_mass_ratio|triton-proton mass ratio
triton molar mass|triton_molar_mass|triton molar mass
triton magnetic moment|triton_magnetic_moment|triton magnetic moment
|triton_magnetic_moment_to_bohr_magneton|triton magnetic moment to Bohr magneton ratio
|triton_magnetic_moment_to_nuclear_magneton|triton magnetic moment to nuclear magneton ratio
triton g-factor|triton_g_factor|triton g-factor
helion mass|helion_mass|helion mass
|helion_mass_u|helion mass in u
|helion_mass_energy_j|helion mass energy equivalent in J
|helion_mass_energy_mev|helion mass energy equivalent in MeV
helion-electron mass ratio|helion_electron_mass_ratio|helion-electron mass ratio
helion-proton mass ratio|helion_proton_mass_ratio|helion-proton mass ratio
helion molar mass|helion_molar_mass|helion molar mass
helion magnetic moment|helion_magnetic_moment|helion magnetic moment
|helion_magnetic_moment_to_bohr_magneton|helion magnetic moment to Bohr magneton ratio
|helion_magnetic_moment_to_nuclear_magneton|helion magnetic moment to nuclear magneton ratio
helion g-factor|helion_g_factor|helion g-factor
bound helion magnetic moment|bound_helion_magnetic_moment|bound helion magnetic moment
µh (3 He)/µB|bound_helion_magnetic_moment_to_bohr_magneton|bound helion magnetic moment to Bohr magneton ratio
µh ( He)/µN|bound_helion_magnetic_moment_to_nuclear_magneton|bound helion magnetic moment to nuclear magneton ratio
µh (3 He)/µp|bound_helion_proton_magnetic_moment_ratio|bound helion to proton magnetic-moment ratio
µh (3 He)/µ′p|bound_helion_shielded_proton_magnetic_moment_ratio|bound helion to shielded proton magnetic-moment ratio
alpha particle mass|alpha_particle_mass|alpha particle mass
|alpha_particle_mass_u|alpha particle mass in u
|alpha_particle_mass_energy_j|alpha particle mass energy equivalent in J
|alpha_particle_mass_energy_mev|alpha particle mass energy equivalent in MeV
alpha particle to electron mass ratio|alpha_particle_electron_mass_ratio|alpha particle to electron mass ratio
alpha particle to proton mass ratio|alpha_particle_proton_mass_ratio|alpha particle to proton mass ratio
alpha particle molar mass|alpha_particle_molar_mass|alpha particle molar mass
alpha particle rms charge radius|alpha_particle_rms_charge_radius|alpha particle rms charge radius
Avogadro constant|avogadro_constant|Avogadro constant
Boltzmann constant|boltzmann_constant|Boltzmann constant
|boltzmann_constant_ev_per_k|Boltzmann constant in eV K-1
|boltzmann_constant_over_h|Boltzmann constant / h
|boltzmann_constant_over_hc|Boltzmann constant / hc
mu      |atomic_mass_constant|atomic mass constant
|atomic_mass_constant_energy_j|atomic mass constant energy equivalent in J
|atomic_mass_constant_energy_mev|atomic mass constant energy equivalent in MeV
molar mass constant|molar_mass_constant|molar mass constant
molar Planck constant|molar_planck_constant|molar Planck constant
molar gas constant|molar_gas_constant|molar gas constant
Faraday constant|faraday_constant|Faraday constant
standard-state pressure|standard_state_pressure|standard-state pressure
standard atmosphere|standard_atmosphere|standard atmosphere
σ  |stefan_boltzmann_constant|Stefan-Boltzmann constant
c1L  |first_radiation_constant_spectral_radiance|first radiation constant for spectral radiance
c1  |first_radiation_constant|first radiation constant
c2  |second_radiation_constant|second radiation constant
b = λmax T|wien_wavelength_displacement_constant|Wien wavelength displacement law constant
b′ = νmax /T|wien_frequency_displacement_constant|Wien frequency displacement law constant
""".splitlines()

SYMBOL_MARKS = ("c1L  ", "c1  ", "c2  ", "µ", "σ", "γ", "ae  ", "mu      ", "sin2")


def norm_unit(text):
    text = re.sub(r"\]\w$", "", text.strip())
    text = text.replace(MINUS, "-").replace("[", "").replace("]", "")
    text = text.replace("\u2126", "ohm").replace("\u03a9", "ohm")
    return re.sub(r"\s+", " ", text).strip()


def parse_row(line):
    """Return (mantissa digits, paren, truncated, exponent, unit, ur) or None."""
    cells = [c.strip() for c in re.split(r" {2,}", line.strip()) if c.strip()]
    if cells and cells[-1].endswith(" exact") and len(cells[-1]) > 6:
        cells[-1:] = [cells[-1][:-6], "exact"]
    for i, cell in enumerate(cells):
        m = CELL.match(cell) if len(cells) >= 2 else None
        if not m:
            continue
        rest = cells[i + 1:]
        unit = m.group(2) or ""
        ur = None
        if rest and (rest[-1] == "exact" or CELL.match(rest[-1])):
            ur = rest[-1]
            rest = rest[:-1]
        if rest and not unit:
            unit = rest[0]
        return m.group(1), unit, ur
    return None


def decode(text):
    m = re.match(r"^([−\d][\d ]*(?:\.[\d ]*\d)?)(?:\((\d+)\))?( \. \. \.)?(?: × 10([−\d]\d*))?$", text)
    if m is None:
        sys.exit(f"cannot read {text!r}")
    mant, paren, trunc, exp = m.groups()
    return mant.replace(" ", "").replace(MINUS, "-"), paren, bool(trunc), int(exp.replace(MINUS, "-")) if exp else 0


def is_hit(anchor, line):
    if anchor == "":
        return True
    if anchor.startswith(" "):
        return line.startswith(anchor)
    if any(s in anchor for s in SYMBOL_MARKS):
        return anchor in line
    return line.strip().startswith(anchor)


def find_row(lines, anchor, pos, end):
    for i in range(pos + 1, end):
        if is_hit(anchor, lines[i]) and parse_row(lines[i]):
            return i
    return None


def full_cell(lines, found, key):
    parsed = parse_row(lines[found])
    if parsed is None:
        sys.exit(f"{key}: row not readable")
    cell, unit, ur = parsed
    if cell.endswith(" \u00d7 10"):
        above = [lines[found - k].strip() for k in (1, 2, 3)]
        above = [a for a in above if re.fullmatch("[\u2212]\\d+", a)]
        if len(above) != 1:
            sys.exit(f"{key}: exponent not readable")
        cell += above[0]
    return cell, unit, ur


def uncertainty_text(key, mant, paren, exp, ur):
    if not paren:
        if ur not in (None, "exact"):
            sys.exit(f"{key}: no uncertainty digits but ur {ur}")
        if ur is None:
            sys.exit(f"{key}: no ur cell")
        return "0"
    if ur == "exact":
        sys.exit(f"{key}: uncertainty and exact together")
    dec = len(mant.split(".")[1]) if "." in mant else 0
    u = Decimal(int(paren)).scaleb(exp - dec)
    if ur:
        urd = Decimal(decode(ur)[0]).scaleb(decode(ur)[3])
        v = Decimal(mant).scaleb(exp)
        if abs(u / abs(v) - urd) > urd * Decimal("0.06"):
            sys.exit(f"second reading disagrees for {key}: {u / abs(v)} vs {urd}")
    return format(u, "E").lower().replace("e+", "e")


def main():
    if len(sys.argv) > 1:
        text = Path(sys.argv[1]).read_text()
    else:
        text = subprocess.run(["pdftotext", "-layout", "docs/sources/arxiv-2409.03787.pdf", "-"],
                              capture_output=True, text=True, check=True).stdout
    lines = text.splitlines()
    start = next(i for i, ln in enumerate(lines) if ln.startswith("TABLE XXXIII: The CODATA"))
    end = next(i for i, ln in enumerate(lines) if i > start and ln.strip().startswith("The full description of [m]"))
    pos = start
    out, skipped = [], []
    for row in ROWS:
        parts = row.split("|")
        anchor, key, name = parts[0], parts[1], parts[2]
        override = parts[3] if len(parts) > 3 else None
        found = find_row(lines, anchor, pos, end)
        if found is None:
            skipped.append(key)
            print("NOT FOUND", key, file=sys.stderr)
            continue
        pos = found
        if key == "__skip":
            continue
        cell, unit, ur = full_cell(lines, found, key)
        mant, paren, trunc, exp = decode(cell)
        unit = override or norm_unit(unit)
        value = f"{mant}e{exp}"
        utext = uncertainty_text(key, mant, paren, exp, ur)
        out.append((key, name, value, utext, unit or "1", "XXXIII", "truncated" if trunc else "digits"))
    header = "key\tname\tvalue\tuncertainty\tunit\ttable\tform\n"
    Path("spec/constants.tsv").write_text(header + "".join("\t".join(r) + "\n" for r in out))
    print(len(out), "rows;", len(skipped), "not found")


if __name__ == "__main__":
    main()
