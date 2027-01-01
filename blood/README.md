# Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)

The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. Written in Blood only: no C library and no Rust library. Licence: MIT OR Apache-2.0.

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

## What it does

The package `ricemath_constants` gives the CODATA 2022 table, with the adjustments of 2014 and 2010. You get a constant from the enumeration `Constant` (for example `.SpeedOfLight`), or from a key, a symbol or a name with `find` and `from_key`. The functions return `f64`, `bool`, `str` and `Measured`, a value with its standard deviation (`value()` and `std_dev()`). The units are SI; `unit` says which. An exact constant has uncertainty 0. The package has no capability: `caps: []`.

## Install

Blood has no package registry. Add the package with `blood pkg add`, with the Git address of this repository, one of `--tag`, `--branch` or `--rev` (a tag, or a full commit), and `--path blood/constants`. Run it in your own Blood package:

```sh
blood pkg add https://github.com/ricemath/ricemath-constants.git --rev FULL_COMMIT_HASH --path blood/constants
```

Use the full 40-digit commit hash of the version that you want in place of `FULL_COMMIT_HASH`; use `--tag NAME` for a tag that the repository has. Then run `blood pkg lock`. The command `blood guide packages` has the details of `blood pkg`.

## Example

```blood
namespace example

pub fn main() -> u8 {
    provide { std.sys.Host } {
        let c = ricemath_constants.speed_of_light()
        std.sys.Stdio.write_out("speed of light: $c m s-1\n") catch { e => { std.sys.Stdio.eprintln("$e")
            return 1 } }
        let mass = ricemath_constants.from_key("electron_mass") catch { _ => { std.sys.Stdio.eprintln("no such constant")
            return 1 } }
        let m = ricemath_constants.measured(mass)
        let v = m.value()
        let s = m.std_dev()
        let u = ricemath_constants.unit(mass)
        std.sys.Stdio.write_out("electron mass: $v +/- $s $u\n") catch { e => { std.sys.Stdio.eprintln("$e")
            return 1 } }
        let bad = ricemath_constants.value_in(mass, 2018) catch { e => {
            std.sys.Stdio.write_out("error: $e\n") catch { w => { std.sys.Stdio.eprintln("$w")
                return 1 } }
            return 0
        } }
        std.sys.Stdio.write_out("unexpected: $bad\n") catch { e => { std.sys.Stdio.eprintln("$e")
            return 1 } }
        1
    }
}
```

The output:

```text
speed of light: 299792458.0 m s-1
electron mass: 9.1093837139e-31 +/- 2.8e-40 kg
error: `year` is out of range: the library has no adjustment of this year, see `years()`
```

## Errors

A function that can fail says `fails { Error }` (or `LookupError`, `UncertainError`). Catch the error with `catch`. The text of an error names the argument and the rule that failed. The program goes on after the error. The last line of the example shows this case: the library has no adjustment of the year 2018.

`find` and `from_key` fail with `LookupError.NotFound` when no constant matches, and with `LookupError.Ambiguous` when two constants match.

## A result with a standard deviation

`measured` and the functions that end in `_u` return a `Measured`. `value()` is the number and `std_dev()` is its standard uncertainty, both in the unit of the constant. An exact constant has `std_dev()` equal to 0.

## Functions

A constant `c` is a `Constant`. The units are those of `unit` (SI, for example `m s-1`). An exact constant has uncertainty 0. The 20 named functions (from `speed_of_light` to `faraday`) have a form that ends in `_u` that returns `Measured`, and a form that ends in `_f32`.

| Call | Returns | What it does |
|---|---|---|
| `value(c)` | `f64` | The value of constant `c`, in its unit (see `unit`). |
| `uncertainty(c)` | `f64` | The standard uncertainty of `c`, in its unit. It is 0.0 for an exact constant. |
| `relative_uncertainty(c)` | `f64` | The relative standard uncertainty of `c`. It has no unit. |
| `unit(c)` | `str` | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `is_exact(c)` | `bool` | True when `c` is exact (no uncertainty). |
| `measured(c)` | `Measured` | The value and the standard uncertainty of `c`, in its unit. |
| `name(c)` | `str` | The name of `c` in plain words. |
| `key(c)` | `str` | The key of `c` in snake case. |
| `find(text)` | `Constant` | The constant that matches `text` (key, symbol or name). Fails with `LookupError`. |
| `from_key(text)` | `Constant` | The constant with this key (ASCII letters of any case). Fails with `LookupError`. |
| `search(text, mut out)` | `u64` | Writes the constants that match `text` into `out`, and gives how many. An empty text matches all. |
| `list()` | `ConstantIter` | An iterator over all constants, in the order of the table. |
| `codata_year()` | `u16` | The year of the CODATA adjustment of the main table. |
| `years()` | `[u16; 3]` | The years of the adjustments that the library has, from the oldest. |
| `value_in(c, year)` | `f64` | The value of `c` in the adjustment of `year`, in its unit. Fails with `Error`. |
| `measured_in(c, year)` | `Measured` | The value and standard uncertainty of `c` in the adjustment of `year`. Fails with `Error`. |
| `is_exact_in(c, year)` | `bool` | True when `c` is exact in the adjustment of `year`. Fails with `Error`. |
| `change_in_sigma(c, from_year, to_year)` | `f64` | The change of `c` between two adjustments, in units of the earlier standard uncertainty. Fails with `Error`. |
| `value_in_f32(c, year)` | `f32` | The form of `value_in` that rounds once to `f32`. |
| `measured_in_f32(c, year)` | `Measured` | The form of `measured_in` for `f32`. |
| `change_in_sigma_f32(c, from_year, to_year)` | `f32` | The form of `change_in_sigma` that rounds once to `f32`. |
| `speed_of_light()` | `f64` | The value of the speed of light in vacuum, in m s-1. |
| `speed_of_light_u()` | `Measured` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `speed_of_light_f32()` | `f32` | The same value as `speed_of_light()`, rounded once to `f32`. |
| `planck()` | `f64` | The value of the Planck constant, in J Hz-1. |
| `planck_u()` | `Measured` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `planck_f32()` | `f32` | The same value as `planck()`, rounded once to `f32`. |
| `reduced_planck()` | `f64` | The value of the reduced Planck constant, in Js. |
| `reduced_planck_u()` | `Measured` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `reduced_planck_f32()` | `f32` | The same value as `reduced_planck()`, rounded once to `f32`. |
| `elementary_charge()` | `f64` | The value of the elementary charge, in C. |
| `elementary_charge_u()` | `Measured` | The value and standard uncertainty of the elementary charge, both in C. |
| `elementary_charge_f32()` | `f32` | The same value as `elementary_charge()`, rounded once to `f32`. |
| `boltzmann()` | `f64` | The value of the Boltzmann constant, in J K-1. |
| `boltzmann_u()` | `Measured` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `boltzmann_f32()` | `f32` | The same value as `boltzmann()`, rounded once to `f32`. |
| `avogadro()` | `f64` | The value of the Avogadro constant, in mol-1. |
| `avogadro_u()` | `Measured` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `avogadro_f32()` | `f32` | The same value as `avogadro()`, rounded once to `f32`. |
| `gas_constant()` | `f64` | The value of the molar gas constant, in J mol-1 K-1. |
| `gas_constant_u()` | `Measured` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gas_constant_f32()` | `f32` | The same value as `gas_constant()`, rounded once to `f32`. |
| `gravitation()` | `f64` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitation_u()` | `Measured` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `gravitation_f32()` | `f32` | The same value as `gravitation()`, rounded once to `f32`. |
| `electron_mass()` | `f64` | The value of the electron mass, in kg. |
| `electron_mass_u()` | `Measured` | The value and standard uncertainty of the electron mass, both in kg. |
| `electron_mass_f32()` | `f32` | The same value as `electron_mass()`, rounded once to `f32`. |
| `proton_mass()` | `f64` | The value of the proton mass, in kg. |
| `proton_mass_u()` | `Measured` | The value and standard uncertainty of the proton mass, both in kg. |
| `proton_mass_f32()` | `f32` | The same value as `proton_mass()`, rounded once to `f32`. |
| `neutron_mass()` | `f64` | The value of the neutron mass, in kg. |
| `neutron_mass_u()` | `Measured` | The value and standard uncertainty of the neutron mass, both in kg. |
| `neutron_mass_f32()` | `f32` | The same value as `neutron_mass()`, rounded once to `f32`. |
| `atomic_mass_constant()` | `f64` | The value of the atomic mass constant, in kg. |
| `atomic_mass_constant_u()` | `Measured` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `atomic_mass_constant_f32()` | `f32` | The same value as `atomic_mass_constant()`, rounded once to `f32`. |
| `fine_structure()` | `f64` | The value of the fine-structure constant, in 1. |
| `fine_structure_u()` | `Measured` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `fine_structure_f32()` | `f32` | The same value as `fine_structure()`, rounded once to `f32`. |
| `vacuum_permittivity()` | `f64` | The value of the vacuum electric permittivity, in F m-1. |
| `vacuum_permittivity_u()` | `Measured` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuum_permittivity_f32()` | `f32` | The same value as `vacuum_permittivity()`, rounded once to `f32`. |
| `vacuum_permeability()` | `f64` | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuum_permeability_u()` | `Measured` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `vacuum_permeability_f32()` | `f32` | The same value as `vacuum_permeability()`, rounded once to `f32`. |
| `stefan_boltzmann()` | `f64` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefan_boltzmann_u()` | `Measured` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `stefan_boltzmann_f32()` | `f32` | The same value as `stefan_boltzmann()`, rounded once to `f32`. |
| `rydberg()` | `f64` | The value of the Rydberg constant, in m-1. |
| `rydberg_u()` | `Measured` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `rydberg_f32()` | `f32` | The same value as `rydberg()`, rounded once to `f32`. |
| `bohr_radius()` | `f64` | The value of the Bohr radius, in m. |
| `bohr_radius_u()` | `Measured` | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohr_radius_f32()` | `f32` | The same value as `bohr_radius()`, rounded once to `f32`. |
| `bohr_magneton()` | `f64` | The value of the Bohr magneton, in J T-1. |
| `bohr_magneton_u()` | `Measured` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `bohr_magneton_f32()` | `f32` | The same value as `bohr_magneton()`, rounded once to `f32`. |
| `faraday()` | `f64` | The value of the Faraday constant, in C mol-1. |
| `faraday_u()` | `Measured` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |
| `faraday_f32()` | `f32` | The same value as `faraday()`, rounded once to `f32`. |

Not in this language: the number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` (the `_u` functions of the named constants are there; the other `_u` forms need a measured number as input; these forms need the shared number types as a Blood package); the functions `value_batch`, `uncertainty_batch`, `relative_uncertainty_batch`, `value_in_batch` and `change_in_sigma_batch` (a loop over the plain function does the same).

## Release notes

No release yet.

## Source

The source of the package is the folder [blood/constants](https://github.com/ricemath/ricemath-constants/tree/main/blood/constants) of this repository.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
