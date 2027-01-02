# Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)




The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. A Kotlin layer over the Java package, with
named and default arguments and results with field names. Java 22 or later. Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index (an `Int`), its key (`"planck"`), its symbol or its name. The functions
are members of the object `com.ricemath.constants.kotlin.Constants`. They return `Double`, `Boolean`,
`String`, `Int`, `IntArray` and `Measured`, a data class with the fields `value` and `stdDev`. The values
of the CODATA 2022 table are the main ones. The adjustments of 2014 and 2010 are there too (`valueIn`,
`measuredIn`, `isExactIn`, `changeInSigma`). All functions are thread safe. Every number is a `Double`;
the library has no `Float` form. The library has no call that takes a whole column of numbers, so it has
no `bulk` or `batch` call.

The package runs on the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build from the source folder with `javac` and `kotlinc`. First compile the Java classes of
`java/src/main/java`, then the Kotlin files of `kotlin/src/main/kotlin`:

```text
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/classes $(find kotlin/src/main/kotlin -name '*.kt')
```

The package calls the C library `ricemath_constants_capi`. The Java loader looks for it in this order:

1. The file named by the system property `ricemath.constants.lib`.
2. The file named by the environment variable `RICEMATH_CONSTANTS_LIB`.
3. The system library path.

When none works, the error names the property `ricemath.constants.lib` and the expected file name
(`libricemath_constants_capi.so`, `libricemath_constants_capi.dylib` or `ricemath_constants_capi.dll`).
Start Java with `--enable-native-access=ALL-UNNAMED` so that Java does not print a warning.

## Example

```kotlin
import com.ricemath.constants.kotlin.Constants

fun main() {
    println(Constants.speedOfLight())
    val key = Constants.fromKey("electron_mass")
    val m = Constants.measured(constant = key)
    println("%.10E +/- %.1E".format(m.value, m.stdDev))
    println(Constants.unit(key))
}
```

Run it:

```text
java --enable-native-access=ALL-UNNAMED -Dricemath.constants.lib=/path/to/libricemath_constants_capi.so -cp build/java:build/classes:build/example:kotlin-stdlib.jar ExampleKt
```

The output:

```text
2.99792458E8
9.1093837139E-31 +/- 2.8E-40
kg
```

## Errors

An input that the library rejects throws `ConstantsException`, an unchecked exception. It has three
functions: `kind()` (`ErrorKind.INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`),
`argument()` (the name of the argument) and `reason()` (the rule that failed). The program goes on after
the error. A year outside 0 to 65535 and an index below 0 are rejected too.

```kotlin
try {
    Constants.valueIn(Constants.fromKey("planck"), 2018)
} catch (e: ConstantsException) {
    println("${e.kind()} ${e.argument()} ${e.reason()}")
}
```

Output:

```text
INVALID_INPUT year the library has no adjustment of this year, see `years()`
```

## Results with a standard deviation

A function with the suffix `U`, and `measured` and `measuredIn`, return `Measured`. Its field `value` is
the value and its field `stdDev` is the standard uncertainty, both in the unit of the constant. An exact
constant has `stdDev` 0.0. The library gives no note with a result.

## Functions

A constant is an `Int` index. `find` takes a key, a symbol or a name. The units are those of `unit` (SI,
for example `m s-1`). The 20 named functions (from `speedOfLight` to `faraday`) have a form with the
suffix `U` that returns `Measured`. A year is a whole number from 0 to 65535. The library has no `Float`
form: the `Float` and uncertain forms share one line only where they exist.

| Call | Returns | What it does |
|---|---|---|
| `value(constant: Int)` | `Double` | The value of the constant, in its unit (see `unit`). |
| `uncertainty(constant: Int)` | `Double` | The standard uncertainty of the constant, in its unit. It is 0.0 for an exact constant. |
| `relativeUncertainty(constant: Int)` | `Double` | The relative standard uncertainty of the constant. It has no unit. |
| `unit(constant: Int)` | `String` | The unit of the constant as text, for example `m s-1`. A number with no unit gives `1`. |
| `isExact(constant: Int)` | `Boolean` | True when the constant is exact (no uncertainty). |
| `measured(constant: Int)` | `Measured` | The value and the standard uncertainty of the constant, in its unit. |
| `name(constant: Int)` | `String` | The name of the constant in plain words. |
| `key(constant: Int)` | `String` | The key of the constant in snake case. |
| `find(text: String)` | `Int` | The index of the constant that matches `text` (key, symbol or name). |
| `fromKey(key: String)` | `Int` | The index of the constant with this exact key (case-sensitive). |
| `search(text: String = "")` | `IntArray` | The indexes of the constants that match `text`. An empty text matches all. |
| `list()` | `IntArray` | The indexes of all constants, in the order of the table. |
| `codataYear()` | `Int` | The year of the CODATA adjustment of the main table. |
| `years()` | `IntArray` | The years of the adjustments that the library has, from the oldest. |
| `valueIn(constant: Int, year: Int)` | `Double` | The value of the constant in the adjustment of `year`, in its unit. |
| `measuredIn(constant: Int, year: Int)` | `Measured` | The value and standard uncertainty of the constant in the adjustment of `year`. |
| `isExactIn(constant: Int, year: Int)` | `Boolean` | True when the constant is exact in the adjustment of `year`. |
| `changeInSigma(constant: Int, fromYear: Int, toYear: Int)` | `Double` | The change of the constant between two adjustments, in units of the earlier standard uncertainty. |
| `speedOfLight()` | `Double` | The value of the speed of light in vacuum, in m s-1. |
| `speedOfLightU()` | `Measured` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `planck()` | `Double` | The value of the Planck constant, in J Hz-1. |
| `planckU()` | `Measured` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `reducedPlanck()` | `Double` | The value of the reduced Planck constant, in Js. |
| `reducedPlanckU()` | `Measured` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `elementaryCharge()` | `Double` | The value of the elementary charge, in C. |
| `elementaryChargeU()` | `Measured` | The value and standard uncertainty of the elementary charge, both in C. |
| `boltzmann()` | `Double` | The value of the Boltzmann constant, in J K-1. |
| `boltzmannU()` | `Measured` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `avogadro()` | `Double` | The value of the Avogadro constant, in mol-1. |
| `avogadroU()` | `Measured` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `gasConstant()` | `Double` | The value of the molar gas constant, in J mol-1 K-1. |
| `gasConstantU()` | `Measured` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gravitation()` | `Double` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitationU()` | `Measured` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `electronMass()` | `Double` | The value of the electron mass, in kg. |
| `electronMassU()` | `Measured` | The value and standard uncertainty of the electron mass, both in kg. |
| `protonMass()` | `Double` | The value of the proton mass, in kg. |
| `protonMassU()` | `Measured` | The value and standard uncertainty of the proton mass, both in kg. |
| `neutronMass()` | `Double` | The value of the neutron mass, in kg. |
| `neutronMassU()` | `Measured` | The value and standard uncertainty of the neutron mass, both in kg. |
| `atomicMassConstant()` | `Double` | The value of the atomic mass constant, in kg. |
| `atomicMassConstantU()` | `Measured` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `fineStructure()` | `Double` | The value of the fine-structure constant, in 1. |
| `fineStructureU()` | `Measured` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `vacuumPermittivity()` | `Double` | The value of the vacuum electric permittivity, in F m-1. |
| `vacuumPermittivityU()` | `Measured` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuumPermeability()` | `Double` | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuumPermeabilityU()` | `Measured` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `stefanBoltzmann()` | `Double` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefanBoltzmannU()` | `Measured` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `rydberg()` | `Double` | The value of the Rydberg constant, in m-1. |
| `rydbergU()` | `Measured` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `bohrRadius()` | `Double` | The value of the Bohr radius, in m. |
| `bohrRadiusU()` | `Measured` | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohrMagneton()` | `Double` | The value of the Bohr magneton, in J T-1. |
| `bohrMagnetonU()` | `Measured` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `faraday()` | `Double` | The value of the Faraday constant, in C mol-1. |
| `faradayU()` | `Measured` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Functions with no Kotlin function

- `value_batch`: Use Constants.value in a Kotlin loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `uncertainty_batch`: Use Constants.uncertainty in a Kotlin loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `relative_uncertainty_batch`: Use Constants.relativeUncertainty in a Kotlin loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `value_in_batch`: Use Constants.valueIn in a Kotlin loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `change_in_sigma_batch`: Use Constants.changeInSigma in a Kotlin loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.

## Release notes

- 0.1.0: first release. CODATA 2022 values, the 2014 and 2010 adjustments, search by key, symbol or name.

## Number types

`Constants` gives `Double`. The object `ConstantsF32` gives the same values as `Float` (single precision): each
function has the name of the plain function and the ending `F32`, and the C library rounds the result one time.

```kotlin
val c: Float = ConstantsF32.speedOfLightF32()                        // 2.9979245E8
val h: MeasuredF32 = ConstantsF32.measuredInF32(Constants.fromKey("planck"), 2018)
```

The first call prints `2.9979245E8`. The second gives a value and a standard uncertainty, both `Float`.
Kotlin has no form with integers of 64 bits or exact ratios: its calls carry `Double` and `Int` only, and the
C forms for them need a structure that the library would have to allocate. The `_u` forms are the functions
that end in `U` (for example `planckU()`). The batch calls have no Kotlin function: use a loop.

The random-input test (`RandomInput.kt`) reads the table that `tools/random_check.py --table FILE` writes from
a new seed on each gate run, and calls each function of the table that this package has, plain functions and
forms. It compares the bits with the Rust result and each form with the plain function. To repeat a failure,
run the tool again with `RICEMATH_RANDOM_SEED=<seed>` (the failure line names the seed).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
