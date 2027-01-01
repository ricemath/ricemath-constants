# Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)




The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. This package is for Swift 6 on Linux. It has
no dependency. The parts for iPhone and Mac are not in this release. Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index (an `Int`), its key (`"planck"`), its symbol or its name. The functions
are static members of `Codata`. They return `Double`, `Bool`, `String`, `[Int]` and `Measured`, a
structure with `value` and `stdDev`. The values of the CODATA 2022 table are the main ones. The
adjustments of 2014 and 2010 are there too (`valueIn`, `measuredIn`, `isExactIn`, `changeInSigma`).
All functions are thread safe. The library computes in `Double`. Each function that gives a number has
a `Float` form (`as: Float.self`) that rounds the `Double` result to `Float`; `Measured` becomes
`MeasuredFloat`. The library has no function for a whole column of numbers.

The package calls the C library `ricemath_constants_capi`.

## Install

1. Build the C library with cargo, in the folder of the repository:

```text
cargo build --release -p ricemath-constants-capi
```

2. Use a path dependency on the `swift/` folder in your `Package.swift`:

```swift
dependencies: [
    .package(path: "/path/to/ricemath-constants/swift"),
],
targets: [
    .executableTarget(name: "App", dependencies: [
        .product(name: "RiceMathConstants", package: "swift"),
    ]),
],
```

3. Build your program and tell the linker where the C library is:

```text
swift build -Xlinker -L -Xlinker /path/to/ricemath-constants/target/release -Xlinker -rpath -Xlinker /path/to/ricemath-constants/target/release
```

The package is not on a package index. Use the path dependency.

## Example

```swift
import RiceMathConstants

do {
    print(try Codata.speedOfLight())
    let m = try Codata.measured(try Codata.fromKey("electron_mass"))
    print(m.value, "+/-", m.stdDev)
    print(try Codata.unit(try Codata.fromKey("electron_mass")))
    _ = try Codata.valueIn(try Codata.fromKey("planck"), 2018)
} catch let e as ConstantsError {
    print(e.kind, e.argument, e.reason)
}
```

The output:

```text
299792458.0
9.1093837139e-31 +/- 2.8e-40
kg
invalidInput year the library has no adjustment of this year, see `years()`
```

## Number types

Each number function has a `Double` form and a `Float` form. The `Float` form comes in two ways: the older
`as: Float.self` call rounds the `Double` result one time; the `F32` call (`planckF32()`) takes the single
precision result of the C library. Both give the same `Float`.

```swift
print(try Codata.speedOfLightF32())
print(try Codata.planckF32())
let m = try Codata.measuredInF32(try Codata.fromKey("planck"), 2014)
print(m.value, m.stdDev)
```

The output:

```text
2.99792448e+08
6.62607e-34
6.62607e-34 8.1e-41
```

This package has no ratio form and no integer form: no function of the C library has an input or a result
that needs them. Forms that need a list or an array are not in this package.

The random-input test (`RandomInputTests`) reads a table that `tools/random_check.py --table FILE` writes with a new seed
on each gate run, and calls each function of the table that this package has. Each result must have the bits of the
Rust result, and each `F32` form must equal the plain function rounded one time. A failed case prints the seed;
repeat it with `RICEMATH_RANDOM_SEED=<seed>` and set `RICEMATH_RANDOM_TABLE` to the new table.
Without `RICEMATH_RANDOM_TABLE` the test prints one line and passes.

## Errors

An input that the library rejects throws `ConstantsError`. It has three members: `kind`
(`ErrorKind.invalidInput`, `.length`, `.overflow`, `.nullPointer` or `.internal`), `argument` (the name
of the argument) and `reason` (the rule that failed). The program goes on after the error. A year
outside 0 to 65535 and an index below 0 are rejected too. The last line of the example shows an error:
the library has no adjustment of the year 2018.

## Results with a standard deviation

`measured`, `measuredIn` and the `U` form of each named constant give a `Measured` with two members:
`value` and `stdDev`. `stdDev` is the standard uncertainty, in the same unit as the value. It is 0 for
an exact constant. In the example, `m.value` is the mass of the electron and `m.stdDev` is its standard
uncertainty. Read the result as "value plus or minus standard deviation", in the unit of the constant.

## Functions

A constant `c` is an `Int` index. `find` takes a key, a symbol or a name. The units are those of `unit`
(SI, for example `m s-1`). An exact constant has uncertainty 0. A year is a whole number from 0 to
65535. Each line shows the `Double` form, the `Float` form and the form with an uncertainty when they
exist. The library has no `bulk` or `batch` call.

| Call | Returns | What it does |
|---|---|---|
| `value(c)`, `value(c, as: Float.self)` | `Double`, `Float` | The value of constant `c`, in its unit (see `unit`). |
| `uncertainty(c)`, `uncertainty(c, as: Float.self)` | `Double`, `Float` | The standard uncertainty of `c`, in its unit. It is 0 for an exact constant. |
| `relativeUncertainty(c)`, `relativeUncertainty(c, as: Float.self)` | `Double`, `Float` | The relative standard uncertainty of `c`. It has no unit. |
| `isExact(c)` | `Bool` | True when `c` is exact (no uncertainty). |
| `measured(c)`, `measured(c, as: Float.self)` | `Measured`, `MeasuredFloat` | The value and the standard uncertainty of `c`, in its unit. |
| `unit(c)` | `String` | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `name(c)` | `String` | The name of `c` in plain words. |
| `key(c)` | `String` | The key of `c` in snake case. |
| `find(text)` | `Int` | The index of the constant that matches `text` (key, symbol or name). |
| `fromKey(text)` | `Int` | The index of the constant with this exact key (case-sensitive). |
| `search(text)` | `[Int]` | The indexes of the constants that match `text`. An empty text matches all. |
| `list()` | `[Int]` | The indexes of all constants, in the order of the table. |
| `codataYear()` | `Int` | The year of the CODATA adjustment of the main table. |
| `years()` | `[Int]` | The years of the adjustments that the library has, from the oldest. |
| `valueIn(c, year)`, `valueIn(c, year, as: Float.self)` | `Double`, `Float` | The value of `c` in the adjustment of `year`, in its unit. |
| `measuredIn(c, year)`, `measuredIn(c, year, as: Float.self)` | `Measured`, `MeasuredFloat` | The value and standard uncertainty of `c` in the adjustment of `year`, in its unit. |
| `isExactIn(c, year)` | `Bool` | True when `c` is exact in the adjustment of `year`. |
| `changeInSigma(c, fromYear, toYear)`, `changeInSigma(c, fromYear, toYear, as: Float.self)` | `Double`, `Float` | The change of `c` between two adjustments, in units of the earlier standard uncertainty (no unit). |
| `speedOfLight()`, `speedOfLight(as: Float.self)`, `speedOfLightU()`, `speedOfLightU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the speed of light in vacuum, in m s-1. The `U` forms also give the standard uncertainty, in m s-1. |
| `planck()`, `planck(as: Float.self)`, `planckU()`, `planckU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Planck constant, in J Hz-1. The `U` forms also give the standard uncertainty, in J Hz-1. |
| `reducedPlanck()`, `reducedPlanck(as: Float.self)`, `reducedPlanckU()`, `reducedPlanckU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the reduced Planck constant, in Js. The `U` forms also give the standard uncertainty, in Js. |
| `elementaryCharge()`, `elementaryCharge(as: Float.self)`, `elementaryChargeU()`, `elementaryChargeU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the elementary charge, in C. The `U` forms also give the standard uncertainty, in C. |
| `boltzmann()`, `boltzmann(as: Float.self)`, `boltzmannU()`, `boltzmannU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Boltzmann constant, in J K-1. The `U` forms also give the standard uncertainty, in J K-1. |
| `avogadro()`, `avogadro(as: Float.self)`, `avogadroU()`, `avogadroU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Avogadro constant, in mol-1. The `U` forms also give the standard uncertainty, in mol-1. |
| `gasConstant()`, `gasConstant(as: Float.self)`, `gasConstantU()`, `gasConstantU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the molar gas constant, in J mol-1 K-1. The `U` forms also give the standard uncertainty, in J mol-1 K-1. |
| `gravitation()`, `gravitation(as: Float.self)`, `gravitationU()`, `gravitationU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. The `U` forms also give the standard uncertainty, in m3 kg-1 s-2. |
| `electronMass()`, `electronMass(as: Float.self)`, `electronMassU()`, `electronMassU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the electron mass, in kg. The `U` forms also give the standard uncertainty, in kg. |
| `protonMass()`, `protonMass(as: Float.self)`, `protonMassU()`, `protonMassU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the proton mass, in kg. The `U` forms also give the standard uncertainty, in kg. |
| `neutronMass()`, `neutronMass(as: Float.self)`, `neutronMassU()`, `neutronMassU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the neutron mass, in kg. The `U` forms also give the standard uncertainty, in kg. |
| `atomicMassConstant()`, `atomicMassConstant(as: Float.self)`, `atomicMassConstantU()`, `atomicMassConstantU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the atomic mass constant, in kg. The `U` forms also give the standard uncertainty, in kg. |
| `fineStructure()`, `fineStructure(as: Float.self)`, `fineStructureU()`, `fineStructureU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the fine-structure constant, in 1. The `U` forms also give the standard uncertainty, in 1. |
| `vacuumPermittivity()`, `vacuumPermittivity(as: Float.self)`, `vacuumPermittivityU()`, `vacuumPermittivityU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the vacuum electric permittivity, in F m-1. The `U` forms also give the standard uncertainty, in F m-1. |
| `vacuumPermeability()`, `vacuumPermeability(as: Float.self)`, `vacuumPermeabilityU()`, `vacuumPermeabilityU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the vacuum magnetic permeability, in N A-2. The `U` forms also give the standard uncertainty, in N A-2. |
| `stefanBoltzmann()`, `stefanBoltzmann(as: Float.self)`, `stefanBoltzmannU()`, `stefanBoltzmannU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. The `U` forms also give the standard uncertainty, in W m-2 K-4. |
| `rydberg()`, `rydberg(as: Float.self)`, `rydbergU()`, `rydbergU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Rydberg constant, in m-1. The `U` forms also give the standard uncertainty, in m-1. |
| `bohrRadius()`, `bohrRadius(as: Float.self)`, `bohrRadiusU()`, `bohrRadiusU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Bohr radius, in m. The `U` forms also give the standard uncertainty, in m. |
| `bohrMagneton()`, `bohrMagneton(as: Float.self)`, `bohrMagnetonU()`, `bohrMagnetonU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Bohr magneton, in J T-1. The `U` forms also give the standard uncertainty, in J T-1. |
| `faraday()`, `faraday(as: Float.self)`, `faradayU()`, `faradayU(as: Float.self)` | `Double`, `Float`, `Measured`, `MeasuredFloat` | The value of the Faraday constant, in C mol-1. The `U` forms also give the standard uncertainty, in C mol-1. |
| `speedOfLightF32()`, `planckF32()`, `reducedPlanckF32()`, `elementaryChargeF32()`, `boltzmannF32()`, `avogadroF32()`, `gasConstantF32()`, `gravitationF32()`, `electronMassF32()`, `protonMassF32()`, `neutronMassF32()`, `atomicMassConstantF32()`, `fineStructureF32()`, `vacuumPermittivityF32()`, `vacuumPermeabilityF32()`, `stefanBoltzmannF32()`, `rydbergF32()`, `bohrRadiusF32()`, `bohrMagnetonF32()`, `faradayF32()` | `Float` | The named constants in single precision, from the C library with no rounding step in Swift. |
| `valueInF32(c, year)` | `Float` | The value of `c` in the adjustment of `year`, in single precision. |
| `measuredInF32(c, year)` | `MeasuredFloat` | The value and standard uncertainty of `c` in the adjustment of `year`, in single precision. |
| `changeInSigmaF32(c, fromYear, toYear)` | `Float` | The change of `c` between two adjustments, in single precision. |

## Functions with no Swift call

- `value_batch`: Use value in a Swift loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `uncertainty_batch`: Use uncertainty in a Swift loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `relative_uncertainty_batch`: Use relativeUncertainty in a Swift loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `value_in_batch`: Use valueIn in a Swift loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `change_in_sigma_batch`: Use changeInSigma in a Swift loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.

## Release notes

- 0.1.0: first release. CODATA 2022 values, the 2014 and 2010 adjustments, search by key, symbol or name. Swift 6 on Linux.

## Link

https://github.com/ricemath/ricemath-constants/tree/main/swift

## C number forms

The forms of this language come with its own task.

`speed_of_light_f32`, `planck_f32`, `reduced_planck_f32`, `elementary_charge_f32`, `boltzmann_f32`, `avogadro_f32`, `gas_constant_f32`, `gravitation_f32`, `electron_mass_f32`, `proton_mass_f32`, `neutron_mass_f32`, `atomic_mass_constant_f32`, `fine_structure_f32`, `vacuum_permittivity_f32`, `vacuum_permeability_f32`, `stefan_boltzmann_f32`, `rydberg_f32`, `bohr_radius_f32`, `bohr_magneton_f32`, `faraday_f32`, `value_in_f32`, `measured_in_f32`, `change_in_sigma_f32` are not exposed by this package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
