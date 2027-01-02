# ricemath-constants for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. The module `ricemath_constants` calls the
C library of this project through `iso_c_binding`. It needs a Fortran 2008 compiler (gfortran) and
`fpm`. Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index, or you find the index with a key (`planck`), a symbol or a name.
The CODATA 2022 table is the main one. The adjustments of 2014 and 2010 are there too.
Every routine ends with an integer `status` and an optional `detail`. No routine stops your program.

## Install

Build the C library, then build this folder with `fpm` and link the C library.

```
cargo build --release -p ricemath-constants-capi
cd fortran
fpm test --link-flag "-L../target/release -Wl,-rpath,$PWD/../target/release"
```

To use it in your own `fpm` project, add this folder as a dependency
(`ricemath-constants = { path = "fortran" }`) and give the same `--link-flag` to `fpm build`.

## Example

```fortran
program example
  use ricemath_constants
  implicit none
  integer :: c, status
  real(dp) :: value, std_dev
  character(len=32) :: unit

  call rm_from_key('electron_mass', c, status)
  call rm_measured(c, value, std_dev, status)
  call rm_unit(c, unit, status)
  print '(es14.8, a, es8.1, 1x, a)', value, ' +/- ', std_dev, trim(unit)
end program
```

Output:

```
9.10938371E-31 +/-  2.8E-40 kg
```

## Errors

A function that the library rejects gives `status` other than `rm_ok` (0). The values are
`rm_invalid_input`, `rm_length`, `rm_overflow`, `rm_null_pointer` and `rm_internal`. Pass a
`type(rm_detail)` as the last argument to get `kind`, `argument` (the input that failed) and `reason`.
The outputs keep their zero value on an error.

```fortran
type(rm_detail) :: d
call rm_value_in(c, 2018, value, status, d)
! status == rm_invalid_input, d%argument == 'year'
```

## Functions

A constant `c` is an `integer` index. Every routine has `status` and the optional `detail` at the end.

| Call | Result |
|---|---|
| `rm_value(c, out)` | The value of constant `c`, in its unit. |
| `rm_uncertainty(c, out)` | The standard uncertainty of `c`, in its unit. It is 0 for an exact constant. |
| `rm_relative_uncertainty(c, out)` | The relative standard uncertainty of `c`. It has no unit. |
| `rm_unit(c, text)` | The unit as text, for example `m s-1`. A number with no unit gives `1`. |
| `rm_is_exact(c, out)` | `out` is true when `c` is exact (`logical`). |
| `rm_measured(c, value, std_dev)` | The value and the standard uncertainty of `c`. |
| `rm_name(c, text)` | The name of `c` in plain words. |
| `rm_key(c, text)` | The key of `c` in snake case. |
| `rm_find(text, index)` | The index of the constant that matches `text` (key, symbol or name). |
| `rm_from_key(text, index)` | The index of the constant with this exact key (case-sensitive). |
| `rm_search(text, out, count)` | The indexes of the constants that match `text`. An empty text matches all. It stops when `out` is full; `count` is the number found. |
| `rm_list(out, count)` | The indexes of all constants, in the order of the table. The status is `rm_length` when `out` is too small; `count` gives the size you need. |
| `rm_codata_year(out)` | The year of the CODATA adjustment of the main table. |
| `rm_years(out, count)` | The years of the adjustments that the library has, from the oldest. |
| `rm_value_in(c, year, out)` | The value of `c` in the adjustment of `year`, in its unit. |
| `rm_measured_in(c, year, value, std_dev)` | The value and standard uncertainty of `c` in the adjustment of `year`. |
| `rm_is_exact_in(c, year, out)` | `out` is true when `c` is exact in the adjustment of `year`. |
| `rm_change_in_sigma(c, from_year, to_year, out)` | The change of `c` between two adjustments, in units of the earlier standard uncertainty. |

The 20 named constants each have two routines: `rm_<name>(out)` gives the value and
`rm_<name>_u(value, std_dev)` gives the value and the standard uncertainty. The names are
`speed_of_light` (m s-1), `planck` (J Hz-1), `reduced_planck` (Js), `elementary_charge` (C),
`boltzmann` (J K-1), `avogadro` (mol-1), `gas_constant` (J mol-1 K-1), `gravitation` (m3 kg-1 s-2),
`electron_mass` (kg), `proton_mass` (kg), `neutron_mass` (kg), `atomic_mass_constant` (kg),
`fine_structure` (1), `vacuum_permittivity` (F m-1), `vacuum_permeability` (N A-2),
`stefan_boltzmann` (W m-2 K-4), `rydberg` (m-1), `bohr_radius` (m), `bohr_magneton` (J T-1) and
`faraday` (C mol-1).

## Number types

The routines above use `real(dp)` (double precision). The module `ricemath_constants_f32` also has
a single-precision form of 23 routines: `rm_<name>_f32` for each of the 20 named constants, and
`rm_value_in_f32`, `rm_measured_in_f32` and `rm_change_in_sigma_f32`. They take and give
`real(sp)` (`real32`). The result is the double result rounded one time to single precision.

```fortran
use ricemath_constants
use ricemath_constants_f32
real(sp) :: c0
integer :: status
call rm_speed_of_light_f32(c0, status)
print '(es15.8)', c0
```

This prints `2.99792448E+08`.

This language has no `_ratio` or `_i64` form: Fortran has no exact ratio type, and the integers of
these routines are only indexes and years. The `_u` routines (value and standard uncertainty) stay in
double precision. The batch routines, the text routines and the list routines have no single-precision
form, because they write arrays or text.

The random-input test is `fortran/test/random_table.f90`. Each test run can draw new inputs with
`tools/random_check.py --table FILE` and the test compares each routine of the table with the result
of the Rust library (the same bits) and each `_f32` form with the plain routine. It passes at once when
`RICEMATH_RANDOM_TABLE` is not set. To repeat a failure, set `RICEMATH_RANDOM_SEED` to the seed that
it prints, and make the table again.

## Release notes

0.1.0: first release of the Fortran module.

Source: https://github.com/ricemath/ricemath-constants/tree/main/fortran

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
