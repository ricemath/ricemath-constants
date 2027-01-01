"""Replay fresh Rust reference bits through the compiled Blood gate program.

Run from the repository root after the fresh Blood check/test/lint/build steps:
python3 -I blood/check/replay.py target/blood/check-main
All transient tables stay in target/blood; this program stores no expected result.
"""

import subprocess
import sys
import time
from pathlib import Path


def main() -> None:
    """Replay intact and damaged tables, checking process status and final output."""
    executable = Path(sys.argv[1]).resolve()
    directory = Path("target/blood")
    directory.mkdir(parents=True, exist_ok=True)
    table = (directory / "table.tsv").read_text(encoding="utf-8")
    rows = table.splitlines()
    if not rows:
        message = "Rust emitted no cases"
        raise RuntimeError(message)

    def run(label: str, text: str, *, valid: bool = False) -> None:
        path = directory / f"{label}.tsv"
        path.write_text(text, encoding="utf-8")
        started = time.monotonic()
        result = subprocess.run(  # noqa: S603 - executable is the local Blood gate build.
            [str(executable), str(path)], check=False, capture_output=True, text=True, timeout=59,
        )
        elapsed = time.monotonic() - started
        output = (result.stdout + result.stderr).splitlines()
        if valid:
            passed = result.returncode == 0 and output == [f"Compared {len(rows)} lines"]
        else:
            passed = (result.returncode != 0 and bool(output)
                      and output[-1].startswith("ERROR: the Blood functions and the table"))
        if not passed:
            message = f"{label}: exit {result.returncode}: {output}"
            raise RuntimeError(message)
        if valid:
            print(result.stdout.strip())
        print(f"{label}: ok ({elapsed:.3f}s)")

    run("intact", table, valid=True)
    # Remove one case while retaining all other cases of the same function.
    run("omitted-case", "\n".join(rows[1:]) + "\n")
    run("omitted-last", "\n".join(rows[:-1]) + "\n")
    run("duplicate", table + rows[0] + "\n")
    name, argument, bits = rows[0].split("\t")
    changed = f"{name}\t{argument}\t{int(bits, 16) ^ 1:016x}"
    run("one-bit", "\n".join([changed, *rows[1:]]) + "\n")
    run("unknown", table + "unknown\t0\t0\n")
    run("absent-function", "\n".join(r for r in rows if not r.startswith("value\t")) + "\n")
    reason = next(r for r in rows if r.startswith("Error.NotFinite\t"))
    prefix, _ = reason.rsplit("\t", 1)
    run("error-reason", table.replace(reason, prefix + "\tchanged reason", 1))
    for function in ("find", "from_key", "search", "list", "codata_year"):
        run(f"absent-{function}", "\n".join(
            r for r in rows if not r.startswith(function + "\t")
        ) + "\n")
    # Require every named export independently; existing lookup rows stay in each table.
    named = (
        "speed_of_light",
        "speed_of_light_u",
        "speed_of_light_f32",
        "planck",
        "planck_u",
        "planck_f32",
        "reduced_planck",
        "reduced_planck_u",
        "reduced_planck_f32",
        "elementary_charge",
        "elementary_charge_u",
        "elementary_charge_f32",
        "boltzmann",
        "boltzmann_u",
        "boltzmann_f32",
        "avogadro",
        "avogadro_u",
        "avogadro_f32",
        "gas_constant",
        "gas_constant_u",
        "gas_constant_f32",
        "gravitation",
        "gravitation_u",
        "gravitation_f32",
        "electron_mass",
        "electron_mass_u",
        "electron_mass_f32",
        "proton_mass",
        "proton_mass_u",
        "proton_mass_f32",
        "neutron_mass",
        "neutron_mass_u",
        "neutron_mass_f32",
        "atomic_mass_constant",
        "atomic_mass_constant_u",
        "atomic_mass_constant_f32",
        "fine_structure",
        "fine_structure_u",
        "fine_structure_f32",
        "vacuum_permittivity",
        "vacuum_permittivity_u",
        "vacuum_permittivity_f32",
        "vacuum_permeability",
        "vacuum_permeability_u",
        "vacuum_permeability_f32",
        "stefan_boltzmann",
        "stefan_boltzmann_u",
        "stefan_boltzmann_f32",
        "rydberg",
        "rydberg_u",
        "rydberg_f32",
        "bohr_radius",
        "bohr_radius_u",
        "bohr_radius_f32",
        "bohr_magneton",
        "bohr_magneton_u",
        "bohr_magneton_f32",
        "faraday",
        "faraday_u",
        "faraday_f32",
    )
    for function in named:
        run(f"absent-{function}", "\n".join(
            r for r in rows if not r.startswith(function + "\t")
        ) + "\n")
    run("named-unknown", table + "named_unknown\t0\t0\n")
    lookup = next(r for r in rows if r.startswith("find\t"))
    run("lookup-unknown", table.replace(lookup, "lookup_unknown\ttext\tNotFound", 1))
    run("lookup-result", table.replace(lookup, lookup.rsplit("\t", 1)[0] + "\twrong", 1))
    run("empty", "")
    run("malformed", table + "value\t0\n")
    # Reordering is permitted: identities, rather than table positions, establish coverage.
    run("reordered", "\n".join(reversed(rows)) + "\n", valid=True)
    print(f"Blood reference replay: {len(rows)} cases; corruption checks passed")


if __name__ == "__main__":
    main()
