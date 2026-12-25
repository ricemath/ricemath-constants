# Methods: named constants

Each function has no argument. It reads one row of the table of the 2022 adjustment (`src/table_2022.rs`, made by `tools/gen_table.py` from `spec/constants.tsv`). The `_u` form of each function gives the same row as a `Measured` number and has no section of its own.

## speed_of_light

What it calculates: the SI value of the speed of light in vacuum, in m s-1.

Steps: it returns the `value` field of `TABLE[Constant::SpeedOfLight as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## planck

What it calculates: the SI value of the Planck constant, in J Hz-1.

Steps: it returns the `value` field of `TABLE[Constant::Planck as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## reduced_planck

What it calculates: the SI value of the reduced Planck constant, in J s.

Steps: it returns the `value` field of `TABLE[Constant::Hbar as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## elementary_charge

What it calculates: the SI value of the elementary charge, in C.

Steps: it returns the `value` field of `TABLE[Constant::ElementaryCharge as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## boltzmann

What it calculates: the SI value of the Boltzmann constant, in J K-1.

Steps: it returns the `value` field of `TABLE[Constant::BoltzmannConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## avogadro

What it calculates: the SI value of the Avogadro constant, in mol-1.

Steps: it returns the `value` field of `TABLE[Constant::AvogadroConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## gas_constant

What it calculates: the SI value of the molar gas constant, in J mol-1 K-1.

Steps: it returns the `value` field of `TABLE[Constant::MolarGasConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## gravitation

What it calculates: the SI value of the Newtonian constant of gravitation, in m3 kg-1 s-2.

Steps: it returns the `value` field of `TABLE[Constant::NewtonianGravitation as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## electron_mass

What it calculates: the SI value of the electron mass, in kg.

Steps: it returns the `value` field of `TABLE[Constant::ElectronMass as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## proton_mass

What it calculates: the SI value of the proton mass, in kg.

Steps: it returns the `value` field of `TABLE[Constant::ProtonMass as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## neutron_mass

What it calculates: the SI value of the neutron mass, in kg.

Steps: it returns the `value` field of `TABLE[Constant::NeutronMass as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## atomic_mass_constant

What it calculates: the SI value of the atomic mass constant, in kg.

Steps: it returns the `value` field of `TABLE[Constant::AtomicMassConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## fine_structure

What it calculates: the SI value of the fine-structure constant, in 1.

Steps: it returns the `value` field of `TABLE[Constant::FineStructureConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## vacuum_permittivity

What it calculates: the SI value of the vacuum electric permittivity, in F m-1.

Steps: it returns the `value` field of `TABLE[Constant::Epsilon0 as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## vacuum_permeability

What it calculates: the SI value of the vacuum magnetic permeability, in N A-2.

Steps: it returns the `value` field of `TABLE[Constant::Mu0 as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## stefan_boltzmann

What it calculates: the SI value of the Stefan-Boltzmann constant, in W m-2 K-4.

Steps: it returns the `value` field of `TABLE[Constant::StefanBoltzmannConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## rydberg

What it calculates: the SI value of the Rydberg constant, in m-1.

Steps: it returns the `value` field of `TABLE[Constant::RydbergConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## bohr_radius

What it calculates: the SI value of the Bohr radius, in m.

Steps: it returns the `value` field of `TABLE[Constant::BohrRadius as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## bohr_magneton

What it calculates: the SI value of the Bohr magneton, in J T-1.

Steps: it returns the `value` field of `TABLE[Constant::BohrMagneton as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.

## faraday

What it calculates: the SI value of the Faraday constant, in C mol-1.

Steps: it returns the `value` field of `TABLE[Constant::FaradayConstant as usize]`. The function is `const`, has no branch, no series and no iteration. The result is the number of the table of CODATA 2022 (Table XXXIII of the document), as the spec file holds it.

Equation: none. Valid range: no argument. Errors: none.

Source: CODATA 2022 Table XXXIII, read directly (see PROVENANCE.md). The number is data, not a derivation.
