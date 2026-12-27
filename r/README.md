# ricemathconstants for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#vb)




The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. R 4.0 or later. Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index, its key (`"planck"`) or a search. The functions return plain R
values: numbers, text, `TRUE` or `FALSE`, and a named vector `c(value =, std_dev =)` for a value with
its uncertainty. The values of the CODATA 2022 table are the main ones. The adjustments of 2014
and 2010 are there too (`value_in`, `measured_in`, `is_exact_in`, `change_in_sigma`).

## Install

The package calls a C library. You need these tools:

- R, version 4.0 or later
- a C compiler (for example gcc or clang)
- Rust, with `cargo`

The steps below work in a fresh copy of the repository. They build the C library in the folder
`capi`, then install the folder `r`. The install needs the path of the library and of its header:

```
git clone https://github.com/ricemath/ricemath-constants.git
cd ricemath-constants
cargo build --release -p ricemath-constants-capi
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" \
RICEMATH_CAPI_LIB="$PWD/target/release/libricemath_constants_capi.a" \
    R CMD INSTALL r
```

## Example

```r
library(ricemathconstants)

print(speed_of_light())            # [1] 299792458  (m s-1)
print(measured("electron_mass"))   #        value      std_dev
                                   # 9.109384e-31 2.800000e-40
print(unit("electron_mass"))       # [1] "kg"
```

## Errors

An input that the library rejects raises an R error of class `ricemath_error`. R does not stop:
you can catch the error with `tryCatch`. The error has three fields: `kind` (`invalid_input`,
`length`, `overflow`, `null_pointer` or `internal`), `argument` (the input that failed) and `reason`
(the rule that failed).

```r
e <- tryCatch(value_in("planck", 2018), ricemath_error = function(e) e)
cat(e$kind, e$argument, e$reason)
# invalid_input year the library has no adjustment of this year, see `years()`
```

## Functions

A constant `c` is a number (index) or a text (key, symbol or name). The 20 named functions have a
`_u` form that returns the named vector `value`, `std_dev`. Note: `find`, `search`, `name`, `key` and
`unit` are short names; call them as `ricemathconstants::find(...)` if another package hides them.

| Call | Returns | What it does |
|---|---|---|
| `value(c)` | number | The value of constant `c`, in its unit (see `unit`). |
| `uncertainty(c)` | number | The standard uncertainty of `c`, in its unit. It is 0.0 for an exact constant. |
| `relative_uncertainty(c)` | number | The relative standard uncertainty of `c`. It has no unit. |
| `unit(c)` | text | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `is_exact(c)` | TRUE or FALSE | True when `c` is exact (no uncertainty). |
| `measured(c)` | named vector `value`, `std_dev` | The value and the standard uncertainty of `c`, in its unit. |
| `name(c)` | text | The name of `c` in plain words. |
| `key(c)` | text | The key of `c` in snake case. |
| `find(text)` | number (index) | The index of the constant that matches `text` (key, symbol or name). |
| `from_key(key_text)` | number (index) | The index of the constant with this exact key (case-sensitive). |
| `search(text)` | vector of indexes | The indexes of the constants that match `text`. An empty text matches all. |
| `list_constants()` | vector of indexes | The indexes of all constants, in the order of the table. |
| `codata_year()` | number (index) | The year of the CODATA adjustment of the main table. |
| `years()` | vector of indexes | The years of the adjustments that the library has, from the oldest. |
| `value_in(c, year)` | number | The value of `c` in the adjustment of `year`, in its unit. |
| `measured_in(c, year)` | named vector `value`, `std_dev` | The value and standard uncertainty of `c` in the adjustment of `year`. |
| `is_exact_in(c, year)` | TRUE or FALSE | True when `c` is exact in the adjustment of `year`. |
| `change_in_sigma(c, from_year, to_year)` | number | The change of `c` between two adjustments, in units of the earlier standard uncertainty. |
| `speed_of_light()` | number | The value of the speed of light in vacuum, in m s-1. |
| `speed_of_light_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `planck()` | number | The value of the Planck constant, in J Hz-1. |
| `planck_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `reduced_planck()` | number | The value of the reduced Planck constant, in Js. |
| `reduced_planck_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `elementary_charge()` | number | The value of the elementary charge, in C. |
| `elementary_charge_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the elementary charge, both in C. |
| `boltzmann()` | number | The value of the Boltzmann constant, in J K-1. |
| `boltzmann_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `avogadro()` | number | The value of the Avogadro constant, in mol-1. |
| `avogadro_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `gas_constant()` | number | The value of the molar gas constant, in J mol-1 K-1. |
| `gas_constant_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gravitation()` | number | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitation_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `electron_mass()` | number | The value of the electron mass, in kg. |
| `electron_mass_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the electron mass, both in kg. |
| `proton_mass()` | number | The value of the proton mass, in kg. |
| `proton_mass_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the proton mass, both in kg. |
| `neutron_mass()` | number | The value of the neutron mass, in kg. |
| `neutron_mass_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the neutron mass, both in kg. |
| `atomic_mass_constant()` | number | The value of the atomic mass constant, in kg. |
| `atomic_mass_constant_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `fine_structure()` | number | The value of the fine-structure constant, in 1. |
| `fine_structure_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `vacuum_permittivity()` | number | The value of the vacuum electric permittivity, in F m-1. |
| `vacuum_permittivity_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuum_permeability()` | number | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuum_permeability_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `stefan_boltzmann()` | number | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefan_boltzmann_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `rydberg()` | number | The value of the Rydberg constant, in m-1. |
| `rydberg_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `bohr_radius()` | number | The value of the Bohr radius, in m. |
| `bohr_radius_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohr_magneton()` | number | The value of the Bohr magneton, in J T-1. |
| `bohr_magneton_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `faraday()` | number | The value of the Faraday constant, in C mol-1. |
| `faraday_u()` | named vector `value`, `std_dev` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Release notes

- 0.1.0: first release. The CODATA 2022 table, the adjustments of 2014 and 2010, lookup by key,
  symbol or name, and the 20 named constants.

## Source

https://github.com/ricemath/ricemath-constants/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
