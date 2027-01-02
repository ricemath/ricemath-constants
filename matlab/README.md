# ricemath constants for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








This package gives the recommended values of the fundamental physical constants (CODATA).
Each constant has a value, a standard uncertainty, a unit and a flag that says if it is exact.
The library has the adjustments of 2010, 2014 and 2022. Arrays work element by element.

## Install

1. Build the C library of this repository: `cargo build --release -p ricemath-constants-capi`.
2. Start MATLAB or Octave in the folder `matlab/` and call `build('<path of libricemath_constants_capi.a>')`.
   This writes the MEX file `ricemath_constants_mex` next to the package.
3. Add the folder `matlab/` to the path: `addpath('matlab')`.

You need a C compiler and `mex` (MATLAB) or `mkoctfile` (Octave).
For Octave, `build.m` runs `CFLAGS="-fno-lto" LDFLAGS="-fno-lto" mkoctfile`: the `mkoctfile` of some machines adds `-flto=auto`, and the link step then stops at times with `lto1: internal compiler error`. Use the same prefix if you call `mkoctfile` by hand.

## Example

```matlab
[v, s] = ricemath.constants.measured('electron_mass');
printf('electron mass = %.9e kg, standard uncertainty = %.1e kg\n', v, s);
disp(ricemath.constants.unit('electron_mass'))
disp(ricemath.constants.is_exact('speed_of_light'))
```

Output:

```text
electron mass = 9.109383714e-31 kg, standard uncertainty = 2.8e-40 kg
kg
1
```

## Constants

A constant is a number (its index, counted from 0) or text (its key, symbol or name).
`ricemath.constants.list()` gives all indexes. `ricemath.constants.find('electron_mass')` gives one index.
A value is in the unit that `ricemath.constants.unit` gives. A number with no unit has the unit `1`.

## How to read an error

A call that the library rejects raises an error. Its identifier is `ricemath:constants:<kind>`.
The message is `<argument>: <reason>`. Octave puts the name of the MEX file before the message.

| Kind | Meaning |
|---|---|
| `invalid_input` | The input has the wrong type, is not a whole number, or no constant or adjustment matches. |
| `overflow` | A number is outside the range of its type (an index is 0 to 4294967295; a year is 0 to 65535). |
| `length` | Two array arguments have different sizes, or a buffer is too small. |
| `null_pointer`, `internal` | A fault of the library. It should not happen. |

```matlab
try
  ricemath.constants.value_in('electron_mass', 2000);
catch err
  disp(err.identifier)   % ricemath:constants:invalid_input
  disp(err.message)      % ... year: the library has no adjustment of this year, see `years()`
end
```

## Functions

Each function is `ricemath.constants.<name>`. Type `help ricemath.constants.<name>` for the help text.
In the lists below, `c` is a constant (a number or text, or an array or cell array of them).

- `value(c)`: the recommended value of a constant, in its unit.
- `uncertainty(c)`: the standard uncertainty, in its unit. It is 0 when the constant is exact.
- `relative_uncertainty(c)`: the uncertainty divided by the absolute value, with no unit. It is 0 when exact.
- `unit(c)`: the unit as text, for example `m s-1`. It is `1` when the number has no unit.
- `is_exact(c)`: true when the constant has no uncertainty.
- `measured(c)`: `[v, s] = measured(c)` gives the value and the standard uncertainty, both in the unit of the constant.
- `name(c)`: the name in plain words, as text.
- `key(c)`: the key in snake case, as text.
- `find(text)`: the index of the constant that matches a key, a symbol or a name (case does not matter).
- `from_key(text)`: the index of the constant with this exact key (case matters).
- `search(text)`: the indexes of the constants that match the text. Empty text matches all.
- `list()`: the indexes of all constants, in the order of the table.
- `codata_year()`: the year of the main table (2022).
- `years()`: the years of the adjustments that the library has, oldest first.
- `value_in(c, year)`: the value of a constant in the adjustment of that year.
- `measured_in(c, year)`: `[v, s]`, the value and standard uncertainty in the adjustment of that year.
- `is_exact_in(c, year)`: true when the constant is exact in the adjustment of that year.
- `change_in_sigma(c, from_year, to_year)`: the change of a constant between two adjustments, in units of the earlier standard uncertainty. It has no unit.

### Batch calls

The MATLAB and Octave interface accepts arrays in its scalar functions. It
evaluates each element through the corresponding C scalar call. The C batch
functions use caller-owned output buffers and have no separate `.m` file or
gateway entry:

- `value_batch`: Use MATLAB `value` with an array of constant identifiers.
- `uncertainty_batch`: Use MATLAB `uncertainty` with an array of constant identifiers.
- `relative_uncertainty_batch`: Use MATLAB `relative_uncertainty` with an array of constant identifiers.
- `value_in_batch`: Use MATLAB `value_in` with an array of constant identifiers and adjustment years.
- `change_in_sigma_batch`: Use MATLAB `change_in_sigma` with an array of constant identifiers and the two adjustment years.

Each input can be a scalar or an array of the same size as the other array
inputs. These calls return MATLAB arrays. An invalid element raises an error;
the C batch functions instead write NaN for failed rows and report the first
failed index. Use the C or Python batch interface when that behavior is needed.

### Functions with no own file

The library has a function for 20 common constants, and a `_u` form that gives the value and the standard uncertainty.
They have no `.m` file: `value('<key>')` and `measured('<key>')` give the same numbers, bit for bit.
The gateway `ricemath_constants_mex` still has them, so `ricemath_constants_mex('planck')` works.

| Function | Same as the key |
|---|---|
| `speed_of_light`, `speed_of_light_u` | `speed_of_light` |
| `planck`, `planck_u` | `planck` |
| `reduced_planck`, `reduced_planck_u` | `hbar` |
| `elementary_charge`, `elementary_charge_u` | `elementary_charge` |
| `boltzmann`, `boltzmann_u` | `boltzmann_constant` |
| `avogadro`, `avogadro_u` | `avogadro_constant` |
| `gas_constant`, `gas_constant_u` | `molar_gas_constant` |
| `gravitation`, `gravitation_u` | `newtonian_gravitation` |
| `electron_mass`, `electron_mass_u` | `electron_mass` |
| `proton_mass`, `proton_mass_u` | `proton_mass` |
| `neutron_mass`, `neutron_mass_u` | `neutron_mass` |
| `atomic_mass_constant`, `atomic_mass_constant_u` | `atomic_mass_constant` |
| `fine_structure`, `fine_structure_u` | `fine_structure_constant` |
| `vacuum_permittivity`, `vacuum_permittivity_u` | `epsilon_0` |
| `vacuum_permeability`, `vacuum_permeability_u` | `mu_0` |
| `stefan_boltzmann`, `stefan_boltzmann_u` | `stefan_boltzmann_constant` |
| `rydberg`, `rydberg_u` | `rydberg_constant` |
| `bohr_radius`, `bohr_radius_u` | `bohr_radius` |
| `bohr_magneton`, `bohr_magneton_u` | `bohr_magneton` |
| `faraday`, `faraday_u` | `faraday_constant` |

## Release notes

- 0.1.0: first version. The functions above, MEX gateway over the C library, tests under Octave.

## Number types

The plain functions give `double`. The forms that end in `_f32` give `single`: the double result rounded one time.
The 20 named constants, `value_in`, `measured_in` and `change_in_sigma` have this form.

```matlab
class(ricemath.constants.speed_of_light_f32())
[v, s] = ricemath.constants.measured_in_f32('electron_mass', 2014);
printf('%s %s\n', class(v), class(s));
disp(ricemath.constants.value_in_f32('planck', 2014) == single(ricemath.constants.value_in('planck', 2014)))
```

Output:

```text
ans = single
single single
1
```

`speed_of_light_f32` and the other named forms have a `.m` file, the same as the functions above.
The plain named getters and the `_u` forms (value and standard uncertainty as `double`) stay in `ricemath_constants_mex`.

This package has no other form, because the library has no such form that fits a MATLAB value with no allocation:

- `_ratio` (an exact fraction): the C result is a structure of two 64-bit integers. MATLAB and Octave have no 64-bit ratio type here, so no wrapper.
- `_i64` (a 64-bit whole number): a `double` cannot hold each 64-bit number, so the binding leaves it out.
- `_batch` forms: see Batch calls above; arrays work in the scalar functions.

No constant is above the range of `single` (about 3.4e38): the largest is the Avogadro constant, near 6e23. A number with no form stays in `double`.

### Random-input test

The test `matlab/tests/test_random.m` reads a table of new random inputs that `python3 -I tools/random_check.py --table FILE` writes with the results of the Rust library.
It calls each function of the table that this package has, and compares the bits with the Rust result and each `_f32` or `_u` form with the plain function.
The first line of the table is `# seed N`; repeat a failed run with `RICEMATH_RANDOM_SEED=N`. Set `RICEMATH_RANDOM_TABLE=FILE` to run the test; with no variable it prints one line and passes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
