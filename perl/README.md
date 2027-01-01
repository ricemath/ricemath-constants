# Math::RiceMath::Constants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)

The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. Perl 5.20 or later.
Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index, its key (`'planck'`) or a search. A function returns a number,
a text, a list in an array reference, or a hash reference with the keys `value` and `std_dev`.
The values of the CODATA 2022 table are the main ones. The adjustments of 2014 and 2010 are there too
(`value_in`, `measured_in`, `is_exact_in`, `change_in_sigma`).

## Install

There is no CPAN release yet. After the first release, install with
`cpanm Math::RiceMath::Constants`. Until then, use the source checkout instructions below.

The module needs the C library `ricemath_constants_capi` and FFI::Platypus. Get a C library
archive from [the releases](https://github.com/ricemath/ricemath-constants/releases), or build
it from this repository with `cargo build --locked --release -p ricemath-constants-capi`.
Set `RICEMATH_CONSTANTS_LIB` to the full path of the library file:
`libricemath_constants_capi.so` on Linux, `libricemath_constants_capi.dylib` on macOS,
or `ricemath_constants_capi.dll` on Windows.

Without that variable, the module tries the optional `Alien::RiceMath` module, then the system
library folders through FFI::CheckLib, then this repository's `target/release` and `target/debug`.
Alien::RiceMath is never required to install the Perl module. To install from a source checkout:

```
cpanm --installdeps ./perl
cd perl && perl Makefile.PL && make && make test && make install
```

## Example

```perl
use Math::RiceMath::Constants qw(speed_of_light measured unit);

print speed_of_light(), "\n";
my $m = measured('electron_mass');
print "$m->{value} $m->{std_dev} ", unit('electron_mass'), "\n";
```

Output:

```
299792458
9.1093837139e-31 2.8e-40 kg
```

## Errors

A function that rejects an input dies with an object of the class `Math::RiceMath::Constants::Error`.
The object has three methods: `kind` (`invalid_input`, `length`, `overflow`, `null_pointer` or `internal`),
`name` (the argument that is wrong) and `reason` (the rule that failed). Print the object to get the text.

```perl
use Math::RiceMath::Constants qw(value_in);

eval { value_in('planck', 2018) };
print join(' | ', $@->kind, $@->name, $@->reason), "\n" if ref $@;
```

Output:

```
invalid_input | year | the library has no adjustment of this year, see `years()`
```

## Functions

A constant `$c` is an index (a whole number) or a text (key, symbol or name). Import a function by its name,
or import all with `use Math::RiceMath::Constants qw(:all)`. Each function has POD.

| Call | Result | What it does |
|---|---|---|
| `value($c)` | number | The value of the constant, in its unit (see `unit`). |
| `uncertainty($c)` | number | The standard uncertainty, in its unit. It is 0 for an exact constant. |
| `relative_uncertainty($c)` | number | The standard uncertainty divided by the value. It has no unit. |
| `unit($c)` | text | The unit as text, for example `m s-1`. A number with no unit gives `1`. |
| `is_exact($c)` | 1 or 0 | 1 when the constant is exact (no uncertainty), else 0. |
| `measured($c)` | hash reference | The value and the standard uncertainty, as `{ value => ..., std_dev => ... }`, in the unit of the constant. |
| `name($c)` | text | The name of the constant in plain words. |
| `key($c)` | text | The key of the constant in snake case. |
| `find($text)` | index | The index of the constant that matches the text (key, symbol or name). |
| `from_key($text)` | index | The index of the constant with this exact key (case-sensitive). |
| `search($text)` | array reference | The indexes of the constants that match the text. An empty text matches all. |
| `list()` | array reference | The indexes of all constants, in the order of the table. |
| `codata_year()` | year | The year of the CODATA adjustment of the main table. |
| `years()` | array reference | The years of the adjustments that the library has, from the oldest. |
| `value_in($c, $year)` | number | The value of the constant in the adjustment of that year, in its unit. |
| `measured_in($c, $year)` | hash reference | The value and standard uncertainty in the adjustment of that year. |
| `is_exact_in($c, $year)` | 1 or 0 | 1 when the constant is exact in the adjustment of that year, else 0. |
| `change_in_sigma($c, $from_year, $to_year)` | number | The change of the constant between two adjustments, in units of the earlier standard uncertainty. It has no unit. |
| `speed_of_light()` | number | The value of the speed of light in vacuum, in m s-1. |
| `speed_of_light_u()` | hash reference | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `planck()` | number | The value of the Planck constant, in J Hz-1. |
| `planck_u()` | hash reference | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `reduced_planck()` | number | The value of the reduced Planck constant, in Js. |
| `reduced_planck_u()` | hash reference | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `elementary_charge()` | number | The value of the elementary charge, in C. |
| `elementary_charge_u()` | hash reference | The value and standard uncertainty of the elementary charge, both in C. |
| `boltzmann()` | number | The value of the Boltzmann constant, in J K-1. |
| `boltzmann_u()` | hash reference | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `avogadro()` | number | The value of the Avogadro constant, in mol-1. |
| `avogadro_u()` | hash reference | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `gas_constant()` | number | The value of the molar gas constant, in J mol-1 K-1. |
| `gas_constant_u()` | hash reference | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gravitation()` | number | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitation_u()` | hash reference | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `electron_mass()` | number | The value of the electron mass, in kg. |
| `electron_mass_u()` | hash reference | The value and standard uncertainty of the electron mass, both in kg. |
| `proton_mass()` | number | The value of the proton mass, in kg. |
| `proton_mass_u()` | hash reference | The value and standard uncertainty of the proton mass, both in kg. |
| `neutron_mass()` | number | The value of the neutron mass, in kg. |
| `neutron_mass_u()` | hash reference | The value and standard uncertainty of the neutron mass, both in kg. |
| `atomic_mass_constant()` | number | The value of the atomic mass constant, in kg. |
| `atomic_mass_constant_u()` | hash reference | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `fine_structure()` | number | The value of the fine-structure constant, in 1. |
| `fine_structure_u()` | hash reference | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `vacuum_permittivity()` | number | The value of the vacuum electric permittivity, in F m-1. |
| `vacuum_permittivity_u()` | hash reference | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuum_permeability()` | number | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuum_permeability_u()` | hash reference | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `stefan_boltzmann()` | number | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefan_boltzmann_u()` | hash reference | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `rydberg()` | number | The value of the Rydberg constant, in m-1. |
| `rydberg_u()` | hash reference | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `bohr_radius()` | number | The value of the Bohr radius, in m. |
| `bohr_radius_u()` | hash reference | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohr_magneton()` | number | The value of the Bohr magneton, in J T-1. |
| `bohr_magneton_u()` | hash reference | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `faraday()` | number | The value of the Faraday constant, in C mol-1. |
| `faraday_u()` | hash reference | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Batch calls

The Perl interface returns scalar values. For table rows, fill a Perl array
with a loop over the corresponding scalar call:

- `value_batch`: Use a Perl loop over `value` to fill the output array.
- `uncertainty_batch`: Use a Perl loop over `uncertainty` to fill the output array.
- `relative_uncertainty_batch`: Use a Perl loop over `relative_uncertainty` to fill the output array.
- `value_in_batch`: Use a Perl loop over `value_in` with each row's adjustment year.
- `change_in_sigma_batch`: Use a Perl loop over `change_in_sigma` with each row's two adjustment years.

These batch calls write into caller-owned double buffers in C and Python;
this Perl interface uses Perl arrays and scalar results instead.

Each named function has a form with `_u` that returns the hash reference. The number has the unit in the table.
A constant with no unit has the unit `1`.

## Release notes

- 0.1.0: first version. The 18 general functions, 20 named functions with their `_u` forms, and the error class.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
