# RM Constants for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








This add-in gives you the recommended values of the physical constants (CODATA) as worksheet functions.
Each constant has a value, a standard uncertainty, a unit and a flag that tells if it is exact.
The add-in works with 64-bit Excel for Windows. It needs no network and no other program.

## Install

1. Save the file `ricemath_constants.xll` in a folder that you trust.
2. In Excel, open File, Options, Add-ins.
3. Pick "Excel Add-ins" in the box Manage, and press Go.
4. Press Browse, pick the file, and press OK.

The functions are in the category "RM Constants" of the function wizard.
All names start with `RM.CONSTANTS.`.

## Example

Type these formulas in the cells A1 to A4:

| Cell | Formula | Result |
|---|---|---|
| A1 | `=RM.CONSTANTS.VALUE("electron_mass")` | `9.1093837139E-31` |
| A2 | `=RM.CONSTANTS.UNCERTAINTY("electron_mass")` | `2.8E-40` |
| A3 | `=RM.CONSTANTS.UNIT("electron_mass")` | `kg` |
| A4 | `=RM.CONSTANTS.RELATIVE_UNCERTAINTY("electron_mass")` | `3.07E-10` (about) |

The speed of light has no uncertainty: `=RM.CONSTANTS.VALUE("speed_of_light")` gives `299792458`,
and `=RM.CONSTANTS.IS_EXACT("speed_of_light")` gives `TRUE`.

## How to read an error

- `#VALUE!` means that the argument has the wrong type, is empty, or is a text that no constant matches.
- `#NUM!` means that a number is not allowed. It is not a whole number, it is not the index of a constant,
  or it is a year that the library does not have.

Each error names one argument in these functions: `c`, `text`, `year`, `from_year` or `to_year`.
Check that argument first.

## The argument `c`

Most functions take a constant `c`. You can give:

- a text: the key (`planck`), the symbol (`c`) or the name (`speed of light in vacuum`). Case does not matter;
- a whole number: the index of the constant. `RM.CONSTANTS.FIND` gives the index of a text.

## Functions

In each line, the result has the unit that `RM.CONSTANTS.UNIT` gives for the constant, unless the line says other.

### About one constant

- `RM.CONSTANTS.VALUE(c)`: the recommended value.
- `RM.CONSTANTS.UNCERTAINTY(c)`: the standard uncertainty, in the unit of the constant. It is 0 for an exact constant.
- `RM.CONSTANTS.RELATIVE_UNCERTAINTY(c)`: the uncertainty divided by the absolute value. It has no unit.
- `RM.CONSTANTS.IS_EXACT(c)`: `TRUE` when the constant is exact, else `FALSE`.
- `RM.CONSTANTS.UNIT(c)`: the unit as text, for example `m s-1`. A number with no unit gives `1`.
- `RM.CONSTANTS.NAME(c)`: the name in plain words, as text.
- `RM.CONSTANTS.KEY(c)`: the key in snake case, as text.

### Find a constant

- `RM.CONSTANTS.FIND(text)`: the index of the constant that matches the key, symbol or name. Case does not matter.
- `RM.CONSTANTS.FROM_KEY(text)`: the index of the constant with this exact key. Case matters.

### Earlier adjustments

The library has the adjustments of 2010, 2014 and 2022. The adjustment of 2018 is not in it.

- `RM.CONSTANTS.CODATA_YEAR()`: the year of the main table (2022).
- `RM.CONSTANTS.VALUE_IN(c, year)`: the value in the adjustment of `year`.
- `RM.CONSTANTS.IS_EXACT_IN(c, year)`: `TRUE` when the constant is exact in that adjustment.
- `RM.CONSTANTS.CHANGE_IN_SIGMA(c, from_year, to_year)`: the change of the value between two adjustments.
  The result is a count of standard uncertainties of the earlier adjustment. It has no unit.

### Named constants

Each function takes no argument and gives the value in the unit shown.

| Function | Constant | Unit |
|---|---|---|
| `RM.CONSTANTS.SPEED_OF_LIGHT()` | speed of light in vacuum | m s-1 |
| `RM.CONSTANTS.PLANCK()` | Planck constant | J Hz-1 |
| `RM.CONSTANTS.REDUCED_PLANCK()` | reduced Planck constant | J s |
| `RM.CONSTANTS.ELEMENTARY_CHARGE()` | elementary charge | C |
| `RM.CONSTANTS.BOLTZMANN()` | Boltzmann constant | J K-1 |
| `RM.CONSTANTS.AVOGADRO()` | Avogadro constant | mol-1 |
| `RM.CONSTANTS.GAS_CONSTANT()` | molar gas constant | J mol-1 K-1 |
| `RM.CONSTANTS.GRAVITATION()` | Newtonian constant of gravitation | m3 kg-1 s-2 |
| `RM.CONSTANTS.ELECTRON_MASS()` | electron mass | kg |
| `RM.CONSTANTS.PROTON_MASS()` | proton mass | kg |
| `RM.CONSTANTS.NEUTRON_MASS()` | neutron mass | kg |
| `RM.CONSTANTS.ATOMIC_MASS_CONSTANT()` | atomic mass constant | kg |
| `RM.CONSTANTS.FINE_STRUCTURE()` | fine-structure constant | 1 (no unit) |
| `RM.CONSTANTS.VACUUM_PERMITTIVITY()` | vacuum electric permittivity | F m-1 |
| `RM.CONSTANTS.VACUUM_PERMEABILITY()` | vacuum magnetic permeability | N A-2 |
| `RM.CONSTANTS.STEFAN_BOLTZMANN()` | Stefan-Boltzmann constant | W m-2 K-4 |
| `RM.CONSTANTS.RYDBERG()` | Rydberg constant | m-1 |
| `RM.CONSTANTS.BOHR_RADIUS()` | Bohr radius | m |
| `RM.CONSTANTS.BOHR_MAGNETON()` | Bohr magneton | J T-1 |
| `RM.CONSTANTS.FARADAY()` | Faraday constant | C mol-1 |

For the uncertainty of a named constant, use `RM.CONSTANTS.UNCERTAINTY` with its key.

### Library functions that are not in Excel

The C library has more functions. These have no worksheet function, for the reasons given:

- `measured`: not in Excel because it gives two numbers; use `VALUE` and `UNCERTAINTY`.
- `measured_in`: not in Excel because it gives two numbers; use `VALUE_IN`.
- `_U` functions of the named constants (for example `speed_of_light_u`): not in Excel because they give two numbers; use `UNCERTAINTY` with the key.
- `search`: not in Excel because it fills a list that the caller provides; use `FIND`.
- `list`: not in Excel because it fills a list that the caller provides; the indexes run from 0 up to the count.
- `years`: not in Excel because it fills a list that the caller provides; the years are 2010, 2014 and 2022.
- `value_batch`: not in Excel because it writes into a caller-provided output array; use `VALUE` in each row.
- `uncertainty_batch`: not in Excel because it writes into a caller-provided output array; use `UNCERTAINTY` in each row.
- `relative_uncertainty_batch`: not in Excel because it writes into a caller-provided output array; use `RELATIVE_UNCERTAINTY` in each row.
- `value_in_batch`: not in Excel because it writes into a caller-provided output array; use `VALUE_IN` in each row.
- `change_in_sigma_batch`: not in Excel because it writes into a caller-provided output array; use `CHANGE_IN_SIGMA` in each row.

## Release notes

### 0.1.0

- First release.
- One worksheet function for each library function that takes and gives numbers or text.
- Values come from the CODATA adjustments of 2022, 2014 and 2010.
- An input that the library rejects gives `#VALUE!` or `#NUM!`.

## Licence

MIT OR Apache-2.0.

## C number forms

The forms of this language come with its own task.

`speed_of_light_f32`, `planck_f32`, `reduced_planck_f32`, `elementary_charge_f32`, `boltzmann_f32`, `avogadro_f32`, `gas_constant_f32`, `gravitation_f32`, `electron_mass_f32`, `proton_mass_f32`, `neutron_mass_f32`, `atomic_mass_constant_f32`, `fine_structure_f32`, `vacuum_permittivity_f32`, `vacuum_permeability_f32`, `stefan_boltzmann_f32`, `rydberg_f32`, `bohr_radius_f32`, `bohr_magneton_f32`, `faraday_f32`, `value_in_f32`, `measured_in_f32`, `change_in_sigma_f32` are not exposed by this package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
