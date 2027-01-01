# com.ricemath.constants for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. No third-party package. Java 22 or later.
Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index (an `int`), its key (`"planck"`), its symbol or its name. The methods are
static members of `com.ricemath.constants.Codata`. They return `double`, `boolean`, `String`, `int[]` and
`Measurement`, a `record` with `value()` and `stdDev()`. The values of the CODATA 2022 table
are the main ones. The adjustments of 2014 and 2010 are there too (`valueIn`, `measuredIn`, `isExactIn`,
`changeInSigma`). All methods are thread safe. Every number is a `double`; the library has no `float` form.

The package calls the C library with the Foreign Function and Memory API (`java.lang.foreign`). It
needs no JNI. Start Java with `--enable-native-access=ALL-UNNAMED` (or the name of your module) so that
Java does not print a warning.

## Install

Add one dependency. The jar holds the native libraries, so you install no C library.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-constants</artifactId>
  <version>0.1.0</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-constants:0.1.0'
```

Platforms in the jar: linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64 and windows-x86_64
(`native/<os>-<arch>/` in the jar). On another platform the error names the platform and the
property `ricemath.constants.lib`.

The package calls the C library `ricemath_constants_capi`. The loader looks for the library in this order:

1. The file named by the system property `ricemath.constants.lib`.
2. The file named by the environment variable `RICEMATH_CONSTANTS_LIB`.
3. The library packed in the jar. The loader writes it to a private temporary folder, loads it and removes it when the program ends.
4. The system library path.

When none works, the error names the property `ricemath.constants.lib` and the expected file name
(`libricemath_constants_capi.so`, `libricemath_constants_capi.dylib` or `ricemath_constants_capi.dll`).

## Example

```java
import com.ricemath.constants.Codata;
import com.ricemath.constants.Measurement;

public class Example {
    public static void main(String[] args) {
        System.out.println(Codata.speedOfLight());
        Measurement m = Codata.measured(Codata.fromKey("electron_mass"));
        System.out.printf("%.10E +/- %.1E%n", m.value(), m.stdDev());
        System.out.println(Codata.unit(Codata.fromKey("electron_mass")));
    }
}
```

Run it:

```text
java --enable-native-access=ALL-UNNAMED -Dricemath.constants.lib=/path/to/libricemath_constants_capi.so -cp constants.jar:. Example
```

The output:

```text
2.99792458E8
9.1093837139E-31 +/- 2.8E-40
kg
```

## Errors

An input that the library rejects throws `ConstantsException`, an unchecked exception. It has three
methods: `kind()` (`ErrorKind.INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`),
`argument()` (the name of the argument) and `reason()` (the rule that failed). The program goes on after
the error. A year outside 0 to 65535 and an index below 0 are rejected too.

```java
try {
    Codata.valueIn(Codata.fromKey("planck"), 2018);
} catch (ConstantsException e) {
    System.out.println(e.kind() + " " + e.argument() + " " + e.reason());
}
```

Output:

```text
INVALID_INPUT year the library has no adjustment of this year, see `years()`
```

## Functions

A constant `c` is an `int` index. `find` takes a key, a symbol or a name. The units are those of `unit`
(SI, for example `m s-1`). An exact constant has uncertainty 0. The 20 named methods (from `speedOfLight`
to `faraday`) have a form with the suffix `U` that returns `Measurement`. A year is a whole number from 0
to 65535.

| Call | Returns | What it does |
|---|---|---|
| `value(int c)` | `double` | The value of constant `c`, in its unit (see `unit`). |
| `uncertainty(int c)` | `double` | The standard uncertainty of `c`, in its unit. It is 0.0 for an exact constant. |
| `relativeUncertainty(int c)` | `double` | The relative standard uncertainty of `c`. It has no unit. |
| `unit(int c)` | `String` | The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `isExact(int c)` | `boolean` | True when `c` is exact (no uncertainty). |
| `measured(int c)` | `Measurement` | The value and the standard uncertainty of `c`, in its unit. |
| `name(int c)` | `String` | The name of `c` in plain words. |
| `key(int c)` | `String` | The key of `c` in snake case. |
| `find(String text)` | `int` | The index of the constant that matches `text` (key, symbol or name). |
| `fromKey(String text)` | `int` | The index of the constant with this exact key (case-sensitive). |
| `search(String text)` | `int[]` | The indexes of the constants that match `text`. An empty text matches all. |
| `list()` | `int[]` | The indexes of all constants, in the order of the table. |
| `codataYear()` | `int` | The year of the CODATA adjustment of the main table. |
| `years()` | `int[]` | The years of the adjustments that the library has, from the oldest. |
| `valueIn(int c, int year)` | `double` | The value of `c` in the adjustment of `year`, in its unit. |
| `measuredIn(int c, int year)` | `Measurement` | The value and standard uncertainty of `c` in the adjustment of `year`. |
| `isExactIn(int c, int year)` | `boolean` | True when `c` is exact in the adjustment of `year`. |
| `changeInSigma(int c, int fromYear, int toYear)` | `double` | The change of `c` between two adjustments, in units of the earlier standard uncertainty. |
| `speedOfLight()` | `double` | The value of the speed of light in vacuum, in m s-1. |
| `speedOfLightU()` | `Measurement` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `planck()` | `double` | The value of the Planck constant, in J Hz-1. |
| `planckU()` | `Measurement` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `reducedPlanck()` | `double` | The value of the reduced Planck constant, in Js. |
| `reducedPlanckU()` | `Measurement` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `elementaryCharge()` | `double` | The value of the elementary charge, in C. |
| `elementaryChargeU()` | `Measurement` | The value and standard uncertainty of the elementary charge, both in C. |
| `boltzmann()` | `double` | The value of the Boltzmann constant, in J K-1. |
| `boltzmannU()` | `Measurement` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `avogadro()` | `double` | The value of the Avogadro constant, in mol-1. |
| `avogadroU()` | `Measurement` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `gasConstant()` | `double` | The value of the molar gas constant, in J mol-1 K-1. |
| `gasConstantU()` | `Measurement` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `gravitation()` | `double` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `gravitationU()` | `Measurement` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `electronMass()` | `double` | The value of the electron mass, in kg. |
| `electronMassU()` | `Measurement` | The value and standard uncertainty of the electron mass, both in kg. |
| `protonMass()` | `double` | The value of the proton mass, in kg. |
| `protonMassU()` | `Measurement` | The value and standard uncertainty of the proton mass, both in kg. |
| `neutronMass()` | `double` | The value of the neutron mass, in kg. |
| `neutronMassU()` | `Measurement` | The value and standard uncertainty of the neutron mass, both in kg. |
| `atomicMassConstant()` | `double` | The value of the atomic mass constant, in kg. |
| `atomicMassConstantU()` | `Measurement` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `fineStructure()` | `double` | The value of the fine-structure constant, in 1. |
| `fineStructureU()` | `Measurement` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `vacuumPermittivity()` | `double` | The value of the vacuum electric permittivity, in F m-1. |
| `vacuumPermittivityU()` | `Measurement` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `vacuumPermeability()` | `double` | The value of the vacuum magnetic permeability, in N A-2. |
| `vacuumPermeabilityU()` | `Measurement` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `stefanBoltzmann()` | `double` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `stefanBoltzmannU()` | `Measurement` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `rydberg()` | `double` | The value of the Rydberg constant, in m-1. |
| `rydbergU()` | `Measurement` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `bohrRadius()` | `double` | The value of the Bohr radius, in m. |
| `bohrRadiusU()` | `Measurement` | The value and standard uncertainty of the Bohr radius, both in m. |
| `bohrMagneton()` | `double` | The value of the Bohr magneton, in J T-1. |
| `bohrMagnetonU()` | `Measurement` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `faraday()` | `double` | The value of the Faraday constant, in C mol-1. |
| `faradayU()` | `Measurement` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Functions with no Java method

The Java package uses scalar methods for rows of a table. These five C batch calls
write into caller-owned buffers and report the first invalid row after completing
the output. Java callers can use a loop over the scalar methods; catch
`ConstantsException` for each invalid row if later rows must still be evaluated.
These loops make one native call per row.

- `value_batch`: Java has no buffer binding for this call; use a loop over `Codata.value`.
- `uncertainty_batch`: Java has no buffer binding for this call; use a loop over `Codata.uncertainty`.
- `relative_uncertainty_batch`: Java has no buffer binding for this call; use a loop over `Codata.relativeUncertainty`.
- `value_in_batch`: Java has no buffer binding for this call; use a loop over `Codata.valueIn`.
- `change_in_sigma_batch`: Java has no buffer binding for this call; use a loop over `Codata.changeInSigma`.

## Number types

`Codata` gives `double`. The class `CodataF32` gives the same values as `float` (single precision): each
method has the name of the plain method and the ending `F32`, and the C library rounds the result one time.

```java
float c = CodataF32.speedOfLightF32();             // 2.99792458E8
MeasurementF32 h = CodataF32.measuredInF32(2, 2014); // value and standard uncertainty as float
```

Java has no form with integers of 64 bits or exact ratios, because its library calls carry `double` and `int` only
and the C forms for them need a structure that the library would have to allocate. The `_u` forms are the methods
that end in `U` (for example `planckU()`). The batch calls have no Java form: use a loop over the plain method.

The random-input test (`RandomInput`) reads the table that `tools/random_check.py --table FILE` writes from a new
seed on each gate run, and calls each function of the table that this package has, plain functions and forms.
It compares the bits with the result of the Rust library and each form with the plain method. To repeat a failure,
run the tool again with `RICEMATH_RANDOM_SEED=<seed>` (the failure line names the seed).

## Release notes

- 0.1.0: first release. CODATA 2022 values, the 2014 and 2010 adjustments, search by key, symbol or name.

## Link

https://github.com/ricemath/ricemath-constants/tree/main/java

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
