# ricemath constants for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)

Physical constants of the CODATA adjustments, as Excel functions.
Each value has its standard uncertainty, its unit and an exact flag.
The functions run on your computer. They need no network.

## Install

1. Build the add-in files: `npm install` and `npm run build` in this folder.
2. Serve the files over HTTPS on `https://localhost:3000`.
3. In Excel choose Insert, My Add-ins, Upload My Add-in. Pick `manifest.xml`.

The functions appear with the prefix `RICEMATH.CONSTANTS.`.

## Example

Type this in a cell:

```
=RICEMATH.CONSTANTS.VALUE("speed_of_light")
```

The cell shows `299792458`.
The next formula gives two cells, the value and the standard uncertainty of the Planck constant:

```
=RICEMATH.CONSTANTS.MEASURED("planck")
```

The cells show `6.62607015E-34` and `0`.
The Planck constant is exact, so its uncertainty is 0.

## Ranges

A function with the input `c` also takes a range.
It gives an array of the same shape.
`RICEMATH.CONSTANTS.MEASURED` over a range gives one row for each cell.

## Errors

A bad input gives an Excel error. The message names the argument.

- `#VALUE!`: the input has the wrong type or is unknown. Example: `c: the text matches no constant`.
- `#NUM!`: a number is out of range. Example: `year: the year is not an adjustment that the library has`.

## Functions that Excel cannot call

- `valueBatch`: This call writes into a caller-owned Float64Array, which a worksheet cannot supply. Use the scalar worksheet function with a range of constant identifiers instead.
- `uncertaintyBatch`: This call writes into a caller-owned Float64Array, which a worksheet cannot supply. Use the scalar worksheet function with a range of constant identifiers instead.
- `relativeUncertaintyBatch`: This call writes into a caller-owned Float64Array, which a worksheet cannot supply. Use the scalar worksheet function with a range of constant identifiers instead.
- `valueInBatch`: This call writes into a caller-owned Float64Array, which a worksheet cannot supply. Use the scalar worksheet function with a range of constant identifiers instead.
- `changeInSigmaBatch`: This call writes into a caller-owned Float64Array, which a worksheet cannot supply. Use the scalar worksheet function with a range of constant identifiers instead.
- `load`: Initializes the WebAssembly module; it has no worksheet result.

## Functions

### `=RICEMATH.CONSTANTS.VALUE(c)`

The recommended value of a constant, in the unit of `unit`.

- Inputs: `c`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.UNCERTAINTY(c)`

The standard uncertainty, in the unit of `unit`; 0 when exact.

- Inputs: `c`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.RELATIVE_UNCERTAINTY(c)`

uncertainty / |value|, no unit; 0 when exact.

- Inputs: `c`.
- Units: none (a ratio).
- Result: one cell.

### `=RICEMATH.CONSTANTS.IS_EXACT(c)`

True when the constant has no uncertainty.

- Inputs: `c`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.MEASURED(c)`

The value with its standard uncertainty, for a calculation with uncertainty.

- Inputs: `c`.
- Units: see `unit`.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.UNIT(c)`

The unit as the document prints it in ASCII; `1` when the number has no unit.

- Inputs: `c`.
- Units: none (the text is the unit).
- Result: one cell.

### `=RICEMATH.CONSTANTS.NAME(c)`

The name in plain words.

- Inputs: `c`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.KEY(c)`

The key in snake case, as in spec/constants.tsv.

- Inputs: `c`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.FIND(text)`

Exact key, then symbol, then name, without regard to case.

- Inputs: `text`.
- Units: none.
- Result: one cell.

### `=RICEMATH.CONSTANTS.FROM_KEY(text)`

Exact key.

- Inputs: `text`.
- Units: none.
- Result: one cell.

### `=RICEMATH.CONSTANTS.SEARCH(text)`

Writes matches into `out`; gives their number.

- Inputs: `text`.
- Units: none.
- Result: a column of cells.

### `=RICEMATH.CONSTANTS.LIST()`

All constants.

- Inputs: none.
- Units: none.
- Result: a column of cells.

### `=RICEMATH.CONSTANTS.CODATA_YEAR()`

The CODATA year.

- Inputs: none.
- Units: none (a year).
- Result: one cell.

### `=RICEMATH.CONSTANTS.YEARS()`

The years of the adjustments that the library has.

- Inputs: none.
- Units: none.
- Result: a column of cells.

### `=RICEMATH.CONSTANTS.VALUE_IN(c, year)`

The value of a constant in the adjustment of `year`.

- Inputs: `c`, `year`.
- Units: see `unit`.
- Result: one cell.

### `=RICEMATH.CONSTANTS.MEASURED_IN(c, year)`

The value and standard uncertainty of a constant in the adjustment of `year`.

- Inputs: `c`, `year`.
- Units: see `unit`.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.IS_EXACT_IN(c, year)`

True when the constant is exact in that adjustment (the Planck constant is not exact in 2014 and exact in 2022).

- Inputs: `c`, `year`.
- Units: none.
- Result: one cell.

### `=RICEMATH.CONSTANTS.CHANGE_IN_SIGMA(c, fromYear, toYear)`

(value in `to_year` - value in `from_year`) / uncertainty in `from_year`.

- Inputs: `c`, `fromYear`, `toYear`.
- Units: none (a count of standard uncertainties).
- Result: one cell.

### `=RICEMATH.CONSTANTS.SPEED_OF_LIGHT()`

The SI value of the speed of light, in m s-1. `speed_of_light_u()` gives a `Measured`.

- Inputs: none.
- Units: m s-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.SPEED_OF_LIGHT_U()`

The value and the standard uncertainty of speed_of_light, as two cells: m s-1.

- Inputs: none.
- Units: m s-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.PLANCK()`

The SI value of the planck, in J Hz-1. `planck_u()` gives a `Measured`.

- Inputs: none.
- Units: J Hz-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.PLANCK_U()`

The value and the standard uncertainty of planck, as two cells: J Hz-1.

- Inputs: none.
- Units: J Hz-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.REDUCED_PLANCK()`

The SI value of the hbar, in J s. `reduced_planck_u()` gives a `Measured`.

- Inputs: none.
- Units: J s.
- Result: one cell.

### `=RICEMATH.CONSTANTS.REDUCED_PLANCK_U()`

The value and the standard uncertainty of reduced_planck, as two cells: J s.

- Inputs: none.
- Units: J s.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.ELEMENTARY_CHARGE()`

The SI value of the elementary charge, in C. `elementary_charge_u()` gives a `Measured`.

- Inputs: none.
- Units: C.
- Result: one cell.

### `=RICEMATH.CONSTANTS.ELEMENTARY_CHARGE_U()`

The value and the standard uncertainty of elementary_charge, as two cells: C.

- Inputs: none.
- Units: C.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.BOLTZMANN()`

The SI value of the boltzmann constant, in J K-1. `boltzmann_u()` gives a `Measured`.

- Inputs: none.
- Units: J K-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.BOLTZMANN_U()`

The value and the standard uncertainty of boltzmann, as two cells: J K-1.

- Inputs: none.
- Units: J K-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.AVOGADRO()`

The SI value of the avogadro constant, in mol-1. `avogadro_u()` gives a `Measured`.

- Inputs: none.
- Units: mol-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.AVOGADRO_U()`

The value and the standard uncertainty of avogadro, as two cells: mol-1.

- Inputs: none.
- Units: mol-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.GAS_CONSTANT()`

The SI value of the molar gas constant, in J mol-1 K-1. `gas_constant_u()` gives a `Measured`.

- Inputs: none.
- Units: J mol-1 K-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.GAS_CONSTANT_U()`

The value and the standard uncertainty of gas_constant, as two cells: J mol-1 K-1.

- Inputs: none.
- Units: J mol-1 K-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.GRAVITATION()`

The SI value of the newtonian gravitation, in m3 kg-1 s-2. `gravitation_u()` gives a `Measured`.

- Inputs: none.
- Units: m3 kg-1 s-2.
- Result: one cell.

### `=RICEMATH.CONSTANTS.GRAVITATION_U()`

The value and the standard uncertainty of gravitation, as two cells: m3 kg-1 s-2.

- Inputs: none.
- Units: m3 kg-1 s-2.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.ELECTRON_MASS()`

The SI value of the electron mass, in kg. `electron_mass_u()` gives a `Measured`.

- Inputs: none.
- Units: kg.
- Result: one cell.

### `=RICEMATH.CONSTANTS.ELECTRON_MASS_U()`

The value and the standard uncertainty of electron_mass, as two cells: kg.

- Inputs: none.
- Units: kg.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.PROTON_MASS()`

The SI value of the proton mass, in kg. `proton_mass_u()` gives a `Measured`.

- Inputs: none.
- Units: kg.
- Result: one cell.

### `=RICEMATH.CONSTANTS.PROTON_MASS_U()`

The value and the standard uncertainty of proton_mass, as two cells: kg.

- Inputs: none.
- Units: kg.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.NEUTRON_MASS()`

The SI value of the neutron mass, in kg. `neutron_mass_u()` gives a `Measured`.

- Inputs: none.
- Units: kg.
- Result: one cell.

### `=RICEMATH.CONSTANTS.NEUTRON_MASS_U()`

The value and the standard uncertainty of neutron_mass, as two cells: kg.

- Inputs: none.
- Units: kg.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.ATOMIC_MASS_CONSTANT()`

The SI value of the atomic mass constant, in kg. `atomic_mass_constant_u()` gives a `Measured`.

- Inputs: none.
- Units: kg.
- Result: one cell.

### `=RICEMATH.CONSTANTS.ATOMIC_MASS_CONSTANT_U()`

The value and the standard uncertainty of atomic_mass_constant, as two cells: kg.

- Inputs: none.
- Units: kg.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.FINE_STRUCTURE()`

The SI value of the fine structure constant, in 1. `fine_structure_u()` gives a `Measured`.

- Inputs: none.
- Units: 1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.FINE_STRUCTURE_U()`

The value and the standard uncertainty of fine_structure, as two cells: 1.

- Inputs: none.
- Units: 1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.VACUUM_PERMITTIVITY()`

The SI value of the epsilon 0, in F m-1. `vacuum_permittivity_u()` gives a `Measured`.

- Inputs: none.
- Units: F m-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.VACUUM_PERMITTIVITY_U()`

The value and the standard uncertainty of vacuum_permittivity, as two cells: F m-1.

- Inputs: none.
- Units: F m-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.VACUUM_PERMEABILITY()`

The SI value of the mu 0, in N A-2. `vacuum_permeability_u()` gives a `Measured`.

- Inputs: none.
- Units: N A-2.
- Result: one cell.

### `=RICEMATH.CONSTANTS.VACUUM_PERMEABILITY_U()`

The value and the standard uncertainty of vacuum_permeability, as two cells: N A-2.

- Inputs: none.
- Units: N A-2.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.STEFAN_BOLTZMANN()`

The SI value of the stefan boltzmann constant, in W m-2 K-4. `stefan_boltzmann_u()` gives a `Measured`.

- Inputs: none.
- Units: W m-2 K-4.
- Result: one cell.

### `=RICEMATH.CONSTANTS.STEFAN_BOLTZMANN_U()`

The value and the standard uncertainty of stefan_boltzmann, as two cells: W m-2 K-4.

- Inputs: none.
- Units: W m-2 K-4.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.RYDBERG()`

The SI value of the rydberg constant, in m-1. `rydberg_u()` gives a `Measured`.

- Inputs: none.
- Units: m-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.RYDBERG_U()`

The value and the standard uncertainty of rydberg, as two cells: m-1.

- Inputs: none.
- Units: m-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.BOHR_RADIUS()`

The SI value of the bohr radius, in m. `bohr_radius_u()` gives a `Measured`.

- Inputs: none.
- Units: m.
- Result: one cell.

### `=RICEMATH.CONSTANTS.BOHR_RADIUS_U()`

The value and the standard uncertainty of bohr_radius, as two cells: m.

- Inputs: none.
- Units: m.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.BOHR_MAGNETON()`

The SI value of the bohr magneton, in J T-1. `bohr_magneton_u()` gives a `Measured`.

- Inputs: none.
- Units: J T-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.BOHR_MAGNETON_U()`

The value and the standard uncertainty of bohr_magneton, as two cells: J T-1.

- Inputs: none.
- Units: J T-1.
- Result: two cells in a row: value, standard uncertainty.

### `=RICEMATH.CONSTANTS.FARADAY()`

The SI value of the faraday constant, in C mol-1. `faraday_u()` gives a `Measured`.

- Inputs: none.
- Units: C mol-1.
- Result: one cell.

### `=RICEMATH.CONSTANTS.FARADAY_U()`

The value and the standard uncertainty of faraday, as two cells: C mol-1.

- Inputs: none.
- Units: C mol-1.
- Result: two cells in a row: value, standard uncertainty.

## Release notes

### 0.1.0

- First release: 58 functions in the namespace `RICEMATH.CONSTANTS`.
- Based on the CODATA 2022 table, with the adjustments of 2010 and 2014.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
