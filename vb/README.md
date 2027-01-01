# Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)




The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. No third-party package. For VB.NET on .NET 10
or later. Licence: MIT OR Apache-2.0.

## What it does

Visual Basic calls the assembly `RiceMath.Constants` (the C# package of this library). You get a constant by
its index (a `UInteger`), its key (`"planck"`), its symbol or its name. The functions are shared members of
`RiceMath.Constants.Codata`. They return `Double`, `Boolean`, `String`, arrays and `Measurement`, a structure with
`Value` and `StdDev`. The CODATA 2022 table is the main one. The adjustments of 2014 and 2010 are there too
(`ValueIn`, `MeasuredIn`, `IsExactIn`, `ChangeInSigma`). Every number is a `Double`; the library has no `Single` form.

VBA in Office is not covered by this page. For Excel, see the [Excel page](../excel/README.md).

## Install

This package is not on a package index. Add a project reference to `csharp/src/RiceMath.Constants.csproj`
in your `.vbproj`:

```text
<ProjectReference Include="../csharp/src/RiceMath.Constants.csproj" />
```

Build the C library (`cargo build --release -p ricemath-constants-capi`). Set the environment variable
`RICEMATH_CONSTANTS_LIB` to the built file (`libricemath_constants_capi.so`, `libricemath_constants_capi.dylib`
or `ricemath_constants_capi.dll`). When the library is not found, the error names this variable.

## Example

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Constants

Module Example
    Sub Main()
        Console.WriteLine(Codata.SpeedOfLight().ToString(CultureInfo.InvariantCulture))
        Dim index As UInteger = Codata.FromKey("electron_mass")
        Dim m As Measurement = Codata.Measured(index)
        Console.WriteLine(m.Value.ToString("E10", CultureInfo.InvariantCulture) & " +/- " & m.StdDev.ToString("E1", CultureInfo.InvariantCulture))
        Console.WriteLine(Codata.Unit(index))
    End Sub
End Module
```

The output:

```text
299792458
9.1093837139E-031 +/- 2.8E-040
kg
```

## Errors

An input that the library rejects throws `ConstantsException`. It has three properties: `Kind`
(`ErrorKind.InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`), `Argument` (the name of the
argument) and `Reason` (the rule that failed). The program goes on after the error.

```vb
Try
    Codata.ValueIn(Codata.FromKey("planck"), 2018US)
Catch e As ConstantsException
    Console.WriteLine(e.Kind.ToString() & " " & e.Argument & " " & e.Reason)
End Try
```

Output:

```text
InvalidInput year the library has no adjustment of this year, see `years()`
```

## A result with a standard deviation

`Measured` and the functions with the suffix `U` return a `Measurement`. `Value` is the number and `StdDev` is
its standard uncertainty, both in the unit of the constant. An exact constant has `StdDev` equal to 0.

## Functions

A constant `c` is a `UInteger` index. `Find` takes a key, a symbol or a name. The units are those of `Unit`
(SI, for example `m s-1`). An exact constant has uncertainty 0. The 20 named methods (from `SpeedOfLight`
to `Faraday`) have a form with the suffix `U` that returns `Measurement`.

| Call | Returns | What it does |
|---|---|---|
| `Value(c As UInteger)` | `Double` | The value of constant `c`, in its unit (see `Unit`). |
| `Uncertainty(c As UInteger)` | `Double` | The standard uncertainty of `c`, in its unit. It is 0.0 for an exact constant. |
| `RelativeUncertainty(c As UInteger)` | `Double` | The relative standard uncertainty of `c`. It has no unit. |
| `Unit(c As UInteger)` | `String` | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `IsExact(c As UInteger)` | `Boolean` | True when `c` is exact (no uncertainty). |
| `Measured(c As UInteger)` | `Measurement` | The value and the standard uncertainty of `c`, in its unit. |
| `Name(c As UInteger)` | `String` | The name of `c` in plain words. |
| `Key(c As UInteger)` | `String` | The key of `c` in snake case. |
| `Find(text As String)` | `UShort` | The index of the constant that matches `text` (key, symbol or name). |
| `FromKey(text As String)` | `UShort` | The index of the constant with this exact key (case-sensitive). |
| `Search(text As String)` | `UInteger()` | The indexes of the constants that match `text`. An empty text matches all. |
| `List()` | `UInteger()` | The indexes of all constants, in the order of the table. |
| `CodataYear()` | `UShort` | The year of the CODATA adjustment of the main table. |
| `Years()` | `UShort()` | The years of the adjustments that the library has, from the oldest. |
| `ValueIn(c As UInteger, year As UShort)` | `Double` | The value of `c` in the adjustment of `year`, in its unit. |
| `MeasuredIn(c As UInteger, year As UShort)` | `Measurement` | The value and standard uncertainty of `c` in the adjustment of `year`. |
| `IsExactIn(c As UInteger, year As UShort)` | `Boolean` | True when `c` is exact in the adjustment of `year`. |
| `ChangeInSigma(c As UInteger, fromYear As UShort, toYear As UShort)` | `Double` | The change of `c` between two adjustments, in units of the earlier standard uncertainty. |
| `SpeedOfLight()` | `Double` | The value of the speed of light in vacuum, in m s-1. |
| `SpeedOfLightU()` | `Measurement` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `Planck()` | `Double` | The value of the Planck constant, in J Hz-1. |
| `PlanckU()` | `Measurement` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `ReducedPlanck()` | `Double` | The value of the reduced Planck constant, in Js. |
| `ReducedPlanckU()` | `Measurement` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `ElementaryCharge()` | `Double` | The value of the elementary charge, in C. |
| `ElementaryChargeU()` | `Measurement` | The value and standard uncertainty of the elementary charge, both in C. |
| `Boltzmann()` | `Double` | The value of the Boltzmann constant, in J K-1. |
| `BoltzmannU()` | `Measurement` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `Avogadro()` | `Double` | The value of the Avogadro constant, in mol-1. |
| `AvogadroU()` | `Measurement` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `GasConstant()` | `Double` | The value of the molar gas constant, in J mol-1 K-1. |
| `GasConstantU()` | `Measurement` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `Gravitation()` | `Double` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `GravitationU()` | `Measurement` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `ElectronMass()` | `Double` | The value of the electron mass, in kg. |
| `ElectronMassU()` | `Measurement` | The value and standard uncertainty of the electron mass, both in kg. |
| `ProtonMass()` | `Double` | The value of the proton mass, in kg. |
| `ProtonMassU()` | `Measurement` | The value and standard uncertainty of the proton mass, both in kg. |
| `NeutronMass()` | `Double` | The value of the neutron mass, in kg. |
| `NeutronMassU()` | `Measurement` | The value and standard uncertainty of the neutron mass, both in kg. |
| `AtomicMassConstant()` | `Double` | The value of the atomic mass constant, in kg. |
| `AtomicMassConstantU()` | `Measurement` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `FineStructure()` | `Double` | The value of the fine-structure constant, in 1. |
| `FineStructureU()` | `Measurement` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `VacuumPermittivity()` | `Double` | The value of the vacuum electric permittivity, in F m-1. |
| `VacuumPermittivityU()` | `Measurement` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `VacuumPermeability()` | `Double` | The value of the vacuum magnetic permeability, in N A-2. |
| `VacuumPermeabilityU()` | `Measurement` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `StefanBoltzmann()` | `Double` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `StefanBoltzmannU()` | `Measurement` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `Rydberg()` | `Double` | The value of the Rydberg constant, in m-1. |
| `RydbergU()` | `Measurement` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `BohrRadius()` | `Double` | The value of the Bohr radius, in m. |
| `BohrRadiusU()` | `Measurement` | The value and standard uncertainty of the Bohr radius, both in m. |
| `BohrMagneton()` | `Double` | The value of the Bohr magneton, in J T-1. |
| `BohrMagnetonU()` | `Measurement` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `Faraday()` | `Double` | The value of the Faraday constant, in C mol-1. |
| `FaradayU()` | `Measurement` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
