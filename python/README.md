# pyrmathconstants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)







The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. No dependency. Python 3.10 or later.
Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index, its key (`"planck"`) or a search. The functions return plain
Python values (`int`, `float`, `str`, `bool`, `list`) and `Measured`, a named tuple
`(value, std_dev)`. The values of the CODATA 2022 table are the main ones. The adjustments of 2014
and 2010 are there too (`value_in`, `measured_in`, `is_exact_in`, `change_in_sigma`).
The functions are thread safe.

## Install

Build the wheel from this folder. It holds the compiled C library of this repository.

```
pip install ./python
```

Use `PYRMATHCONSTANTS_LIB=/path/to/libricemath_constants_capi.so` to load another build of the library.

## Example

```python
import pyrmathconstants as rm

print(rm.speed_of_light())  # 299792458.0 (m s-1)
print(rm.measured("electron_mass"))  # Measured(value=9.1093837139e-31, std_dev=2.8e-40)
print(rm.unit("electron_mass"))  # kg
```

## Number types

The plain functions return Python `float` values with double precision. Add `_f32` to
any of the 20 named getters, or to `value_in`, `measured_in` or `change_in_sigma`, for
single precision. The C library rounds each result once to `f32`; Python returns that
rounded number as a `float`. `measured_in_f32` returns a `Measured` pair of these floats.
No NumPy import is needed. For example:

```python
import pyrmathconstants as rm

print(rm.speed_of_light())  # 299792458.0
print(rm.speed_of_light_f32())  # 299792448.0
print(rm.measured_in_f32("speed_of_light", rm.codata_year()))  # Measured(value=299792448.0, std_dev=0.0)
```

There are no integer or ratio forms: no function takes a real parameter. A constant
index and an adjustment year select a table entry; they are checked integers, not
real inputs. An integer such as `2**53 + 1` is rejected as an index or year. Named
getters take no arguments. Booleans are refused as indexes and years. A fraction
with denominator zero is already rejected by Python's `fractions.Fraction`.

The lookup and list functions (`find`, `from_key`, `search`, `list`, `codata_year`,
`years`) and the flag function `is_exact_in` have no f32 form because they return
text, indexes, years or flags. The generic getters keep their existing forms. For a single precision result, use
a named getter or select an adjustment with `value_in_f32` or `measured_in_f32`.
None of these functions takes a list, structure or array of real inputs.

## Errors

An input that the library rejects raises `ConstantsError`, a subclass of `ValueError`. A number
too large for its type raises `ConstantsOverflowError`, which is also an `OverflowError`.
The error has three fields: `kind` (`invalid_input`, `length`, `overflow`, `null_pointer` or
`internal`), `name` (the argument) and `reason` (the rule that failed).

```python
try:
    rm.value_in("planck", 2018)
except rm.ConstantsError as e:
    print(
        e.kind, e.name, e.reason
    )  # invalid_input year the library has no adjustment of this year, see `years()`
```

## Functions

A constant `c` is an `int` (index) or a `str` (key, symbol or name). Each function has a docstring
with its unit and an example. The 20 named functions have a `_u` form that returns `Measured`.

| Call | Returns | What it does |
|---|---|---|
| `value(c: ConstantRef)` | `float` | The value of constant ``c``, in its unit (see ``unit``). |
| `uncertainty(c: ConstantRef)` | `float` | The standard uncertainty of ``c``, in its unit. It is 0.0 for an exact constant. |
| `relative_uncertainty(c: ConstantRef)` | `float` | The relative standard uncertainty of ``c``. It has no unit. |
| `unit(c: ConstantRef)` | `str` | The unit of ``c`` as text, for example ``m s-1``. A number with no unit gives ``1``. |
| `is_exact(c: ConstantRef)` | `bool` | True when ``c`` is exact (no uncertainty). |
| `measured(c: ConstantRef)` | `Measured` | The value and the standard uncertainty of ``c``, in its unit. |
| `name(c: ConstantRef)` | `str` | The name of ``c`` in plain words. |
| `key(c: ConstantRef)` | `str` | The key of ``c`` in snake case. |
| `find(text: str)` | `int` | The index of the constant that matches ``text`` (key, symbol or name). |
| `from_key(key_text: str)` | `int` | The index of the constant with this exact key (case-sensitive). |
| `search(text: str)` | `list[int]` | The indexes of the constants that match ``text``. An empty text matches all. |
| `list()` | `list[int]` | The indexes of all constants, in the order of the table. |
| `codata_year()` | `int` | The year of the CODATA adjustment of the main table. |
| `years()` | `list[int]` | The years of the adjustments that the library has, from the oldest. |
| `value_in(c: ConstantRef, year: int)` | `float` | The value of ``c`` in the adjustment of ``year``, in its unit. |
| `measured_in(c: ConstantRef, year: int)` | `Measured` | The value and standard uncertainty of ``c`` in the adjustment of ``year``. |
| `is_exact_in(c: ConstantRef, year: int)` | `bool` | True when ``c`` is exact in the adjustment of ``year``. |
| `change_in_sigma(c: ConstantRef, from_year: int, to_year: int)` | `float` | The change of ``c`` between two adjustments, in units of the earlier standard uncertainty. |
| `speed_of_light()` | `float` | The value of the speed of light in vacuum, in m s-1. |
| `speed_of_light_u()` | `Measured` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `planck()` | `float` | The value of the Planck constant, in J Hz-1. |
| `planck_u()` | `Measured` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `reduced_planck()` | `float` | The value of the reduced Planck constant, in Js. |
| `reduced_planck_u()` | `Measured` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `elementary_charge()` | `float` | The value of the elementary charge, in C. |
| `elementary_charge_u()` | `Measured` | The value and standard uncertainty of the elementary charge, both in C. |
| `boltzmann()` | `float` | The value of the Boltzmann constant, in J K-1. |
| `boltzmann_u()` | `Measured` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `avogadro()` | `float` | The value of the Avogadro constant, in mol-1. |
| `avogadro_u()` | `Measured` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `gas_constant()` | `float` | The value of the molar gas constant, in J mol-1 K-1. |
| `gas_constant_u()` | `Measured` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gravitation()` | `float` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitation_u()` | `Measured` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `electron_mass()` | `float` | The value of the electron mass, in kg. |
| `electron_mass_u()` | `Measured` | The value and standard uncertainty of the electron mass, both in kg. |
| `proton_mass()` | `float` | The value of the proton mass, in kg. |
| `proton_mass_u()` | `Measured` | The value and standard uncertainty of the proton mass, both in kg. |
| `neutron_mass()` | `float` | The value of the neutron mass, in kg. |
| `neutron_mass_u()` | `Measured` | The value and standard uncertainty of the neutron mass, both in kg. |
| `atomic_mass_constant()` | `float` | The value of the atomic mass constant, in kg. |
| `atomic_mass_constant_u()` | `Measured` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `fine_structure()` | `float` | The value of the fine-structure constant, in 1. |
| `fine_structure_u()` | `Measured` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `vacuum_permittivity()` | `float` | The value of the vacuum electric permittivity, in F m-1. |
| `vacuum_permittivity_u()` | `Measured` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuum_permeability()` | `float` | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuum_permeability_u()` | `Measured` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `stefan_boltzmann()` | `float` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefan_boltzmann_u()` | `Measured` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `rydberg()` | `float` | The value of the Rydberg constant, in m-1. |
| `rydberg_u()` | `Measured` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `bohr_radius()` | `float` | The value of the Bohr radius, in m. |
| `bohr_radius_u()` | `Measured` | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohr_magneton()` | `float` | The value of the Bohr magneton, in J T-1. |
| `bohr_magneton_u()` | `Measured` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `faraday()` | `float` | The value of the Faraday constant, in C mol-1. |
| `faraday_u()` | `Measured` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Release notes

### 0.1.0

- First release for Python: all the constants of CODATA 2022 with value, uncertainty, unit and exact flag.
- Lookup by key and search; the adjustments of 2014 and 2010; `change_in_sigma`.
- The 20 named functions with their `_u` forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
