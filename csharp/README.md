# RiceMath.Constants for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. No third-party package. .NET 10 or later.
Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index (a `uint`), its key (`"planck"`), its symbol or its name. The methods are
static members of `RiceMath.Constants.Codata`. They return `double`, `bool`, `string`, arrays and
`Measurement`, a `readonly record struct` with `Value` and `StdDev`. The values of the CODATA 2022 table
are the main ones. The adjustments of 2014 and 2010 are there too (`ValueIn`, `MeasuredIn`, `IsExactIn`,
`ChangeInSigma`). All methods are thread safe. Every number is a `double`; the library has no `float` form.

## Install

Add the package to your .NET project:

```sh
dotnet add package RiceMath.Constants
```

The package includes the native library for Linux x64 and ARM64 (`linux-x64`, `linux-arm64`),
macOS Intel and Apple Silicon (`osx-x64`, `osx-arm64`), and Windows x64 (`win-x64`).
The loader finds the bundled library automatically. No separate C library installation or
library environment variable is needed.

For a custom native build, `RICEMATH_CONSTANTS_LIB` selects a library file. It takes precedence
over the bundled library and the system search path.

## Example

```csharp
using RiceMath.Constants;

Console.WriteLine(Codata.SpeedOfLight());                       // 299792458
var m = Codata.Measured(Codata.FromKey("electron_mass"));
Console.WriteLine($"{m.Value:E10} +/- {m.StdDev:E1}");          // 9.1093837139E-031 +/- 2.8E-040
Console.WriteLine(Codata.Unit(Codata.FromKey("electron_mass"))); // kg
```

The output on Linux:

```text
299792458
9.1093837139E-031 +/- 2.8E-040
kg
```

## Errors

An input that the library rejects throws `ConstantsException`. It has three properties: `Kind`
(`ErrorKind.InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the
argument) and `Reason` (the rule that failed). The program goes on after the error.

```csharp
try
{
    Codata.ValueIn(Codata.FromKey("planck"), 2018);
}
catch (ConstantsException e)
{
    Console.WriteLine($"{e.Kind} {e.Argument} {e.Reason}");
}
```

Output:

```text
InvalidInput year the library has no adjustment of this year, see `years()`
```

## F# and Visual Basic

The assembly is a normal .NET assembly, so other .NET languages call it the same way.

```fsharp
open RiceMath.Constants

let c = Codata.SpeedOfLight()
let m = Codata.Measured(Codata.FromKey "electron_mass")
printfn "%g %g" c m.Value   // 2.99792e+08 9.10938e-31
```

```vb
Imports RiceMath.Constants

Module Example
    Sub Main()
        Dim m = Codata.Measured(Codata.FromKey("electron_mass"))
        Console.WriteLine(Codata.SpeedOfLight())   ' 299792458
        Console.WriteLine(m.StdDev)                ' 2.8E-40
    End Sub
End Module
```

## Functions

A constant `c` is a `uint` index. `Find` takes a key, a symbol or a name. The units are those of `Unit`
(SI, for example `m s-1`). An exact constant has uncertainty 0. The 20 named methods (from `SpeedOfLight`
to `Faraday`) have a form with the suffix `U` that returns `Measurement`.

| Call | Returns | What it does |
|---|---|---|
| `Value(uint c)` | `double` | The value of constant `c`, in its unit (see `Unit`). |
| `Uncertainty(uint c)` | `double` | The standard uncertainty of `c`, in its unit. It is 0.0 for an exact constant. |
| `RelativeUncertainty(uint c)` | `double` | The relative standard uncertainty of `c`. It has no unit. |
| `Unit(uint c)` | `string` | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `IsExact(uint c)` | `bool` | True when `c` is exact (no uncertainty). |
| `Measured(uint c)` | `Measurement` | The value and the standard uncertainty of `c`, in its unit. |
| `Name(uint c)` | `string` | The name of `c` in plain words. |
| `Key(uint c)` | `string` | The key of `c` in snake case. |
| `Find(string text)` | `ushort` | The index of the constant that matches `text` (key, symbol or name). |
| `FromKey(string text)` | `ushort` | The index of the constant with this exact key (case-sensitive). |
| `Search(string text)` | `uint[]` | The indexes of the constants that match `text`. An empty text matches all. |
| `List()` | `uint[]` | The indexes of all constants, in the order of the table. |
| `CodataYear()` | `ushort` | The year of the CODATA adjustment of the main table. |
| `Years()` | `ushort[]` | The years of the adjustments that the library has, from the oldest. |
| `ValueIn(uint c, ushort year)` | `double` | The value of `c` in the adjustment of `year`, in its unit. |
| `MeasuredIn(uint c, ushort year)` | `Measurement` | The value and standard uncertainty of `c` in the adjustment of `year`. |
| `IsExactIn(uint c, ushort year)` | `bool` | True when `c` is exact in the adjustment of `year`. |
| `ChangeInSigma(uint c, ushort fromYear, ushort toYear)` | `double` | The change of `c` between two adjustments, in units of the earlier standard uncertainty. |
| `SpeedOfLight()` | `double` | The value of the speed of light in vacuum, in m s-1. |
| `SpeedOfLightU()` | `Measurement` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `Planck()` | `double` | The value of the Planck constant, in J Hz-1. |
| `PlanckU()` | `Measurement` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `ReducedPlanck()` | `double` | The value of the reduced Planck constant, in Js. |
| `ReducedPlanckU()` | `Measurement` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `ElementaryCharge()` | `double` | The value of the elementary charge, in C. |
| `ElementaryChargeU()` | `Measurement` | The value and standard uncertainty of the elementary charge, both in C. |
| `Boltzmann()` | `double` | The value of the Boltzmann constant, in J K-1. |
| `BoltzmannU()` | `Measurement` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `Avogadro()` | `double` | The value of the Avogadro constant, in mol-1. |
| `AvogadroU()` | `Measurement` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `GasConstant()` | `double` | The value of the molar gas constant, in J mol-1 K-1. |
| `GasConstantU()` | `Measurement` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `Gravitation()` | `double` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `GravitationU()` | `Measurement` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `ElectronMass()` | `double` | The value of the electron mass, in kg. |
| `ElectronMassU()` | `Measurement` | The value and standard uncertainty of the electron mass, both in kg. |
| `ProtonMass()` | `double` | The value of the proton mass, in kg. |
| `ProtonMassU()` | `Measurement` | The value and standard uncertainty of the proton mass, both in kg. |
| `NeutronMass()` | `double` | The value of the neutron mass, in kg. |
| `NeutronMassU()` | `Measurement` | The value and standard uncertainty of the neutron mass, both in kg. |
| `AtomicMassConstant()` | `double` | The value of the atomic mass constant, in kg. |
| `AtomicMassConstantU()` | `Measurement` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `FineStructure()` | `double` | The value of the fine-structure constant, in 1. |
| `FineStructureU()` | `Measurement` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `VacuumPermittivity()` | `double` | The value of the vacuum electric permittivity, in F m-1. |
| `VacuumPermittivityU()` | `Measurement` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `VacuumPermeability()` | `double` | The value of the vacuum magnetic permeability, in N A-2. |
| `VacuumPermeabilityU()` | `Measurement` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `StefanBoltzmann()` | `double` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `StefanBoltzmannU()` | `Measurement` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `Rydberg()` | `double` | The value of the Rydberg constant, in m-1. |
| `RydbergU()` | `Measurement` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `BohrRadius()` | `double` | The value of the Bohr radius, in m. |
| `BohrRadiusU()` | `Measurement` | The value and standard uncertainty of the Bohr radius, both in m. |
| `BohrMagneton()` | `double` | The value of the Bohr magneton, in J T-1. |
| `BohrMagnetonU()` | `Measurement` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `Faraday()` | `double` | The value of the Faraday constant, in C mol-1. |
| `FaradayU()` | `Measurement` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Functions with no C# method

The C# package uses scalar methods for rows of a table. These five C batch calls
write into caller-owned buffers and report the first invalid row after completing
the output. C# callers can use a loop over the scalar methods; catch
`ConstantsException` for each invalid row if later rows must still be evaluated.
These loops make one native call per row.

- `value_batch`: C# has no buffer binding for this call; use a loop over `Codata.Value`.
- `uncertainty_batch`: C# has no buffer binding for this call; use a loop over `Codata.Uncertainty`.
- `relative_uncertainty_batch`: C# has no buffer binding for this call; use a loop over `Codata.RelativeUncertainty`.
- `value_in_batch`: C# has no buffer binding for this call; use a loop over `Codata.ValueIn`.
- `change_in_sigma_batch`: C# has no buffer binding for this call; use a loop over `Codata.ChangeInSigma`.

## Release notes

- 0.1.0: first release. CODATA 2022 values, the 2014 and 2010 adjustments, search by key, symbol or name.

## Link

https://github.com/ricemath/ricemath-constants/tree/main/csharp

## Number types

Each constant has a `double` form, a `float` form and an uncertain form. The name of the `float` form ends in `F32`: it takes and gives `float`, and it is the plain result rounded one time to single precision.

```csharp
float c = Codata.SpeedOfLightF32();
Console.WriteLine(c.ToString("F0"));                             // 299792448
var h = Codata.MeasuredInF32(Codata.FromKey("planck"), 2014);
Console.WriteLine(h.Value.ToString("E6"));                       // 6.626070E-034
```

The forms that this language does not have:

- Ratio and integer forms: the C library has none, because its inputs are constant indexes and years, not real numbers. A denominator of 0 and integers above 2^53 do not occur.
- A single-precision form has no input range to overflow: each result of the table is inside the range of `float`.
- No `F32` form writes to a buffer: the `*_batch` functions stay without a binding, as said above.

The random-input test runs in the test program of the package. It reads a table of new random inputs, with the results of the Rust library, from the file named by `RICEMATH_RANDOM_TABLE`, and compares each function that this package has: the same bits as Rust, and each `F32` form equal to the plain function rounded one time.
A failed case prints the seed, the function, the inputs, both results and the line `repeat with RICEMATH_RANDOM_SEED=<seed>`; make the table again with that variable to get the same cases.
With no variable set (on your computer) the test prints one line and passes; with `RICEMATH_RANDOM_REQUIRED=1` a missing table or a table with no case for this package is a failure.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
