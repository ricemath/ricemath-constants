# ricemath-constants for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. You call the C library of this
project from GnuCOBOL 3 or later. Licence: MIT OR Apache-2.0.

## What it does

A constant is a number: its index (`RM-C-PLANCK`). You get the value, the uncertainty, the unit and
the name of a constant by its index. You find an index by key, symbol or name. The values of the
CODATA 2022 table are the main ones. The adjustments of 2014 and 2010 are there too.
No function allocates memory, keeps state or stops your program.

## Install

You need `cobc` (GnuCOBOL 3 or later) and the C library `libricemath_constants_capi` (build it with
`cargo build -p ricemath-constants-capi`). The folder `cobol/copy` holds the copybooks:

| Copybook | What it holds |
| --- | --- |
| `RMSTATUS.cpy` | The status codes (`RM-CONSTANTS-OK` and the errors) and the text sizes. |
| `RMDETAIL.cpy` | The error detail, `RM-CONSTANTS-DETAIL` (the C struct `rm_constants_detail`). |
| `RMKEYS.cpy` | The index of each constant, `RM-C-<KEY>`, for example `RM-C-SPEED-OF-LIGHT`. |

Compile with the static library (or use `-L` and `-lricemath_constants_capi` for the shared one):

```
cobc -x -free -fstatic-call -I cobol/copy -o example cobol/example/example.cob \
    target/debug/libricemath_constants_capi.a -lpthread -ldl -lm
```

`-fstatic-call` is needed: it makes `CALL "name"` a link-time call. A `CALL` with the name in a
variable does not find a C function.

## Example

```cobol
       call "rm_constants_speed_of_light" using by reference c-value
           by reference RM-CONSTANTS-DETAIL returning status-rc
       display "speed of light: " c-value " m s-1"
```

The complete program is `cobol/example/example.cob`. It prints:

```
speed of light: 299792458 m s-1 (status +0000000000)
planck: 6.62607015E-34 J s (status +0000000000)
error +0000000001: the constant index is not below the count of `rm_constants_list`
```

## How to pass the arguments

- `double` is `USAGE COMP-2`. A `double *` is `BY REFERENCE` a COMP-2 item.
- `uint32_t` (a constant index) is `USAGE BINARY-LONG UNSIGNED`, passed `BY VALUE`.
- `uint16_t` (a year) is `USAGE BINARY-SHORT UNSIGNED`, passed `BY VALUE`.
- `int32_t` outputs and the status are `USAGE BINARY-LONG`. `size_t` is `USAGE BINARY-C-LONG UNSIGNED`.
- Text going in is `BY REFERENCE` an alphanumeric item with its length `BY VALUE`. No final 0 byte is needed.
- Text coming out goes to your buffer: give the buffer and its length. `needed` gets the size with the final 0 byte.
- The last argument is the detail. Pass `RM-CONSTANTS-DETAIL`, or `BY VALUE` a `USAGE POINTER` set to `NULL` if you do not want it.
- Use `RETURNING` a `BINARY-LONG` item to get the status.

The C library has no function that takes a callback. So no function needs a `PROCEDURE-POINTER`.
Every function of the header can be called from COBOL.

## How to read an error

Each function returns a status. `RM-CONSTANTS-OK` (0) means success. Any other value is an error:

| Status | Name | Meaning |
| --- | --- | --- |
| 1 | `RM-CONSTANTS-INVALID-INPUT` | The input is not valid: an unknown constant, key or year. |
| 2 | `RM-CONSTANTS-LENGTH` | Your buffer is too small. `needed` or `count` gives the size to use. |
| 3 | `RM-CONSTANTS-OVERFLOW` | A number is too big. |
| 4 | `RM-CONSTANTS-NULL-POINTER` | A pointer that must be set is `NULL`. |
| 5 | `RM-CONSTANTS-INTERNAL` | A fault of the library. |

On an error the outputs do not change. The detail has `RM-DETAIL-KIND`, the name of the wrong
argument in `RM-DETAIL-ARGUMENT` and the reason in `RM-DETAIL-REASON` (text padded with 0 bytes).
The program does not stop.

## Functions

C is the index of a constant (`RM-C-...`). Y is a year (2010, 2014 or 2022). Every function takes the
detail as last argument and returns the status.

| Function | Inputs | Result |
| --- | --- | --- |
| `rm_constants_value` | C | The value of the constant, in its unit. |
| `rm_constants_uncertainty` | C | The standard uncertainty. It is 0 for an exact constant. |
| `rm_constants_relative_uncertainty` | C | The relative standard uncertainty, with no unit. |
| `rm_constants_is_exact` | C | 1 when the constant is exact, else 0. |
| `rm_constants_measured` | C | The value and the standard uncertainty. |
| `rm_constants_unit` | C, buffer, length | The unit as text (`m s-1`; a number with no unit gives `1`). |
| `rm_constants_name` | C, buffer, length | The name of the constant in plain words. |
| `rm_constants_key` | C, buffer, length | The key of the constant in snake case. |
| `rm_constants_find` | text, length | The index of the constant that has this key, symbol or name. |
| `rm_constants_from_key` | text, length | The index of the constant with this exact key (case-sensitive). |
| `rm_constants_search` | text, length, table, size | The indexes of the constants that match the text, and their count. An empty text matches all. |
| `rm_constants_list` | table, size | The indexes of all constants, and their count. |
| `rm_constants_codata_year` | none | The year of the CODATA adjustment of the main table. |
| `rm_constants_years` | table, size | The years of the adjustments that the library has, from the oldest, and their number. |
| `rm_constants_value_in` | C, Y | The value of the constant in the adjustment of Y. |
| `rm_constants_measured_in` | C, Y | The value and the standard uncertainty in the adjustment of Y. |
| `rm_constants_is_exact_in` | C, Y | 1 when the constant is exact in the adjustment of Y, else 0. |
| `rm_constants_change_in_sigma` | C, from year, to year | The change of a constant between two adjustments, in units of the earlier standard uncertainty. |

Twenty constants also have a function of their own name, with no index: `rm_constants_speed_of_light`,
`planck`, `reduced_planck`, `elementary_charge`, `boltzmann`, `avogadro`, `gas_constant`,
`gravitation`, `electron_mass`, `proton_mass`, `neutron_mass`, `atomic_mass_constant`,
`fine_structure`, `vacuum_permittivity`, `vacuum_permeability`, `stefan_boltzmann`, `rydberg`,
`bohr_radius`, `bohr_magneton` and `faraday` (all with the prefix `rm_constants_`). Each gives the
value. With the suffix `_u` it gives the value and the standard uncertainty.

## Number types

Each function that returns a real number has a single-precision form with the ending `_f32`.
It gives a `COMP-1` item, and its value is the plain `COMP-2` result rounded one time.

```cobol
       01 c-f32 usage comp-1.
       call "rm_constants_planck_f32" using by reference c-f32
           by reference RM-CONSTANTS-DETAIL returning status-rc
       display "planck (single precision): " c-f32
```

It prints:

```
planck (single precision): 6.6260702E-34
```

The forms `_u` (value and standard uncertainty) of the named constants are there too. This language
has no `_ratio` and no integer forms: the library has none for constants, because a constant is
a measured real number and not an exact ratio. The `*_batch` functions need caller-owned arrays and
are not in this binding; call the scalar function for each row.

The random-input test (`cobol/tests/random.cob`) reads a table of new inputs that the library made
with `tools/random_check.py`, calls each function of the table that this binding has, and compares
the bits with the Rust result and the `_f32` forms with the plain function. When a case fails, it
prints the seed and both results: repeat it with `RICEMATH_RANDOM_SEED=<seed>`. Without
`RICEMATH_RANDOM_TABLE` the test prints one line and passes.

## Release notes

- First release: the COBOL copybooks and an example over the C library.

## Source

https://github.com/ricemath/ricemath-constants/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
