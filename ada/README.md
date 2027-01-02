# ricemath_constants (Ada)

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








This library gives the CODATA physical constants to your Ada program. Each constant has a value, a
standard uncertainty, a unit and a flag that says if it is exact. Every number is a `Long_Float`.
The library has the CODATA adjustments of 2010, 2014 and 2022. It needs no memory allocation of
yours and does not read files.

## Install

The library is the Alire crate `ricemath_constants`. It uses Ada 2022.

1. Add the crate from the source folder: `alr with ricemath_constants --use=./path/to/ricemath-constants/ada`.
2. Write `with Ricemath_Constants;` in your units.
3. Build as usual with `alr build`.

Without Alire, add `ricemath_constants.gpr` to your project file with `with`.

## Example

This program finds the Planck constant by its symbol, prints four facts about it, and then asks for
a name that does not exist.

```ada
with Ada.Exceptions;
with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Constants;

procedure Example is
   use Ada.Text_IO;
   use Ricemath_Constants;

   H : constant Constant_Id := Find ("h");
begin
   Put_Line ("key: " & Key (H));
   Put_Line ("unit: " & Unit (H));
   Put_Line ("exact: " & Boolean'Image (Is_Exact (H)));
   Put ("value: ");
   Ada.Long_Float_Text_IO.Put (Value (H), Fore => 1, Aft => 8, Exp => 3);
   New_Line;
   declare
      Ignored : constant Constant_Id := Find ("no such constant");
   begin
      Put_Line (Key (Ignored));
   end;
exception
   when E : Constants_Error =>
      Put_Line ("error: " & Ada.Exceptions.Exception_Message (E));
end Example;
```

The program prints:

```text
key: planck
unit: J Hz-1
exact: TRUE
value: 6.62607015E-34
error: NotFound Text: no constant has this key, symbol or name: no such constant
```

## How to read an error

A call with an input that the library rejects raises `Constants_Error`. Read the message with
`Ada.Exceptions.Exception_Message`. The message has this form:

```text
<kind> <argument name>: <reason>
```

The kind is one of three words:

- `NotFound`: no constant matches the text.
- `Ambiguous`: more than one constant matches the text.
- `OutOfRange`: the year, or the constant in that year, is not in the library.

The argument name is the name of the input that the library rejects, for example `Text`,
`Key_Text`, `From_Year` or `c`. In the example above the kind is `NotFound` and the argument
is `Text`.

## Functions

All functions are in the package `Ricemath_Constants`, and `C` is a `Constant_Id`. The unit of a
value is the text that `Unit` gives. A calculation with an uncertainty uses `Measured_Number`: a
record with the fields `Number` and `Std_Dev`. An exact number has a `Std_Dev` of 0.

### Constants

- `Value (C)`: the recommended value, in the unit of `Unit`. Result: `Long_Float`. No error.
- `Uncertainty (C)`: the standard uncertainty, in the unit of `Unit`; 0 when exact. No error.
- `Relative_Uncertainty (C)`: uncertainty divided by the absolute value. No unit. 0 when exact.
- `Unit (C)`: the unit as ASCII text, for example `m s-1`. A number with no unit gives `1`.
- `Is_Exact (C)`: True when the constant has no uncertainty.
- `Measured (C)`: the value with its standard uncertainty as a `Measured_Number`.
- `Name (C)`: the name in plain words.
- `Key (C)`: the key in snake case, for example `speed_of_light`.

### Lookup

- `Find (Text)`: by key, then symbol, then name, without regard to case. Raises `NotFound` or
  `Ambiguous` for the argument `Text`.
- `From_Key (Key_Text)`: by exact key, with case. Raises `NotFound` for the argument `Key_Text`.
- `Search (Text, Found)`: writes the constants whose key, name or alias holds `Text` into `Found`,
  from `Found'First`, and gives the number written. It stops when `Found` is full. No error.
- `List`: all constants as a `Constant_Array`. No error.
- `Codata_Year`: the CODATA year of the main table, 2022. No unit apart from the year.

### Earlier adjustments

The inputs are a constant and a year. A year that the library does not have, or a constant that the
year does not have, raises `OutOfRange` for the argument `Year` (or `From_Year`, `To_Year`) or `c`.

- `Years`: the years of the adjustments: 2010, 2014 and 2022. No error.
- `Value_In (C, Year)`: the value in that adjustment, in the unit of `Unit`.
- `Measured_In (C, Year)`: the value with its standard uncertainty in that adjustment.
- `Is_Exact_In (C, Year)`: True when the constant is exact in that adjustment. The Planck
  constant is not exact in 2014 and is exact in 2022.
- `Change_In_Sigma (C, From_Year, To_Year)`: (value in `To_Year` minus value in `From_Year`)
  divided by the uncertainty in `From_Year`. No unit: the result counts standard uncertainties.
  It raises `OutOfRange` for `From_Year` when the constant is exact in `From_Year`.

### Named constants

These functions are in the child package `Ricemath_Constants.Named`. None has an input. Each
gives the value in the unit shown. The form with `_U` gives a `Measured_Number`. None raises an error.

- `Speed_Of_Light` and `Speed_Of_Light_U`: no input. Result: the value in m s-1; `_U` gives the value with its standard deviation.
- `Planck` and `Planck_U`: no input. Result: the value in J Hz-1; `_U` gives the value with its standard deviation.
- `Reduced_Planck` and `Reduced_Planck_U`: no input. Result: the value in J s; `_U` gives the value with its standard deviation.
- `Elementary_Charge` and `Elementary_Charge_U`: no input. Result: the value in C; `_U` gives the value with its standard deviation.
- `Boltzmann` and `Boltzmann_U`: no input. Result: the value in J K-1; `_U` gives the value with its standard deviation.
- `Avogadro` and `Avogadro_U`: no input. Result: the value in mol-1; `_U` gives the value with its standard deviation.
- `Gas_Constant` and `Gas_Constant_U`: no input. Result: the value in J mol-1 K-1; `_U` gives the value with its standard deviation.
- `Gravitation` and `Gravitation_U`: no input. Result: the value in m3 kg-1 s-2; `_U` gives the value with its standard deviation.
- `Electron_Mass` and `Electron_Mass_U`: no input. Result: the value in kg; `_U` gives the value with its standard deviation.
- `Proton_Mass` and `Proton_Mass_U`: no input. Result: the value in kg; `_U` gives the value with its standard deviation.
- `Neutron_Mass` and `Neutron_Mass_U`: no input. Result: the value in kg; `_U` gives the value with its standard deviation.
- `Atomic_Mass_Constant` and `Atomic_Mass_Constant_U`: no input. Result: the value in kg; `_U` gives the value with its standard deviation.
- `Fine_Structure` and `Fine_Structure_U`: no input. Result: the value in 1; `_U` gives the value with its standard deviation.
- `Vacuum_Permittivity` and `Vacuum_Permittivity_U`: no input. Result: the value in F m-1; `_U` gives the value with its standard deviation.
- `Vacuum_Permeability` and `Vacuum_Permeability_U`: no input. Result: the value in N A-2; `_U` gives the value with its standard deviation.
- `Stefan_Boltzmann` and `Stefan_Boltzmann_U`: no input. Result: the value in W m-2 K-4; `_U` gives the value with its standard deviation.
- `Rydberg` and `Rydberg_U`: no input. Result: the value in m-1; `_U` gives the value with its standard deviation.
- `Bohr_Radius` and `Bohr_Radius_U`: no input. Result: the value in m; `_U` gives the value with its standard deviation.
- `Bohr_Magneton` and `Bohr_Magneton_U`: no input. Result: the value in J T-1; `_U` gives the value with its standard deviation.
- `Faraday` and `Faraday_U`: no input. Result: the value in C mol-1; `_U` gives the value with its standard deviation.

## Functions that the library does not have

The Rust methods `Measured::new`, `Measured::exact`, `Measured::value` and `Measured::std_dev`
are not functions here: use the record `Measured_Number` and its fields `Number` and `Std_Dev`.
The Ada library has every other public function of the Rust library.

No function is absent at present.

## Number types

`Real` is `Long_Float`. The single-precision form of a function has the ending `_F32` and gives
`Real_32` (`Interfaces.IEEE_Float_32`). The library calculates in double precision and rounds the
result one time to single precision. A result above the single-precision range raises
`Constants_Error` with the kind `OutOfRange` and the argument `Number`. `Round_To_F32 (Number)` does
the same rounding for your own number. `Measured_In_F32` gives a `Measured_Number_F32`, a record of two
`Real_32` fields. Add `use type Ricemath_Constants.Real_32;` to compare or calculate with them.

```ada
with Ada.Exceptions;
with Ada.Text_IO;
with Ricemath_Constants;
with Ricemath_Constants.Named;

procedure Forms is
   use Ada.Text_IO;
   use Ricemath_Constants;
begin
   Put_Line ("double: " & Real'Image (Named.Planck));
   Put_Line ("single: " & Real_32'Image (Named.Planck_F32));
   Put_Line ("single, earlier adjustment: " & Real_32'Image (Value_In_F32 (Find ("h"), 2014)));
   declare
      Big : constant Real_32 := Round_To_F32 (1.0E300);
   begin
      Put_Line (Real_32'Image (Big));
   end;
exception
   when E : Constants_Error =>
      Put_Line ("error: " & Ada.Exceptions.Exception_Message (E));
end Forms;
```

The program prints:

```text
double:  6.62607015000000E-34
single:  6.62607E-34
single, earlier adjustment:  6.62607E-34
error: OutOfRange Number: the result is above the range of single precision
```

- Forms with `_F32`: the named constants, `Value_In_F32`, `Measured_In_F32` and `Change_In_Sigma_F32`.
- The measured form of a named constant is `_U`, as before.
- No ratio or integer form: no function of this library has a real-number input.
- No form for `Unit`, `Name`, `Key`, `Find`, `From_Key`, `Search`, `List`, `Years`, `Is_Exact` and
  `Is_Exact_In`: they give text, a list or a Boolean, not a real number.
- No form for the batch functions: this binding gives scalar results and no caller-owned output buffers.

### Random-input test

The test program `random_check` reads a table of new random cases with the results of the Rust library,
and calls each plain function and each form that this package has, by name.
It compares each result with the Rust result and each `_F32` and `_U` form with the plain function.
A failed case prints the seed, the function, the inputs and both results; set `RICEMATH_RANDOM_SEED` to that
seed when you make the table again to repeat it.

## Release notes

### 0.1.0

- First release of the Ada library with the CODATA 2022 table.
- Lookup by key, symbol or name, and search by text.
- The adjustments of 2010 and 2014, with `Change_In_Sigma`.
- 20 named constants, each with a `_U` form.
- One exception, `Constants_Error`, with the kind and the argument name in its message.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
