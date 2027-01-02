# ricemath-constants for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








This library gives the recommended values of the fundamental physical constants (CODATA). Each constant has its value, its standard uncertainty, its unit and a flag that says if it is exact. You get a constant by its name, by its key or by a search. You can use the value in a calculation with uncertainty.

The library has CODATA 2022. It also has the 2014 and 2010 adjustments, to compare them. It uses only the Go standard library.

## Install

Get the source folder of this library. In your own module, point to the `go/` folder:

```
go mod edit -replace ricemath.com/constants=./path/to/ricemath-constants/go
go mod edit -require ricemath.com/constants@v0.0.0
```

Import the package with the name `constants`. It needs Go 1.24 or later.

## Example

```go
package main

import (
	"errors"
	"fmt"

	constants "ricemath.com/constants"
)

func main() {
	c, _ := constants.SpeedOfLight()
	fmt.Println("speed of light:", c)

	m, _ := constants.Measured(constants.ConstElectronMass)
	unit, _ := constants.Unit(constants.ConstElectronMass)
	fmt.Println("electron mass:", m.Value, "+/-", m.StdDev, unit)

	_, err := constants.Find("no such constant")
	var e *constants.Error
	if errors.As(err, &e) {
		fmt.Println("not found:", errors.Is(err, constants.ErrNotFound), "argument:", e.Input)
	}
	fmt.Println(err)
}
```

Output:

```
speed of light: 2.99792458e+08
electron mass: 9.1093837139e-31 +/- 2.8e-40 kg
not found: true argument: text
not found: `text`: no constant matches "no such constant"
```

## How to read an error

Each function gives a result and an `error`. When the input is bad, the error is a `*constants.Error`. Use `errors.Is` to test its kind. Use `errors.As` to read the name of the argument in `Input` and the broken rule in `Rule`.

| Kind | Meaning |
| --- | --- |
| `ErrNotFound` | No constant or year matches the input. |
| `ErrAmbiguous` | The text means two constants. `First` and `Second` are their keys. |
| `ErrOutOfRange` | The input is outside the valid range. |
| `ErrNotFinite` | The input is not a finite number. |

The text of an error has the form: kind, the argument in back quotes, the rule.

## Functions

A `Constant` is a value such as `constants.ConstPlanck`. `List` gives all of them. A function that takes a `Constant` gives `ErrOutOfRange` with the argument `c` for a number that is not a constant. The unit of a value is the text from `Unit`, for example `m s-1`.

### Properties of a constant

- `Value(c)`: the recommended value, in the unit of `Unit`. Result: `float64`.
- `Uncertainty(c)`: the standard uncertainty, in the unit of `Unit`; 0 when exact. Result: `float64`.
- `RelativeUncertainty(c)`: uncertainty divided by the absolute value. No unit; 0 when exact. Result: `float64`.
- `Unit(c)`: the unit in ASCII text; `1` when the number has no unit. Result: `string`.
- `IsExact(c)`: true when the constant has no uncertainty. Result: `bool`.
- `Measured(c)`: the value with its standard uncertainty, in the unit of `Unit`. Result: `MeasuredNumber` with the fields `Value` and `StdDev`.
- `Name(c)`: the name in plain words. Result: `string`.
- `Key(c)`: the key in snake case, for example `speed_of_light`. Result: `string`.

### Named constants

Each function below has no input. It gives the value in the unit that `Unit` gives. The same name with `U` at the end (for example `PlanckU`) gives a `MeasuredNumber`.

- `SpeedOfLight`, `Planck`, `ReducedPlanck`, `ElementaryCharge`, `Boltzmann`, `Avogadro`, `GasConstant`, `Gravitation`.
- `ElectronMass`, `ProtonMass`, `NeutronMass`, `AtomicMassConstant`, `FineStructure`.
- `VacuumPermittivity`, `VacuumPermeability`, `StefanBoltzmann`, `Rydberg`, `BohrRadius`, `BohrMagneton`, `Faraday`.
- `SpeedOfLightU`, `PlanckU`, `ReducedPlanckU`, `ElementaryChargeU`, `BoltzmannU`, `AvogadroU`, `GasConstantU`, `GravitationU`, `ElectronMassU`, `ProtonMassU`, `NeutronMassU`, `AtomicMassConstantU`, `FineStructureU`, `VacuumPermittivityU`, `VacuumPermeabilityU`, `StefanBoltzmannU`, `RydbergU`, `BohrRadiusU`, `BohrMagnetonU`, `FaradayU`.

### Lookup

- `Find(text)`: looks for a constant by key, symbol, name or alias, without regard to case. Input: text. Result: `Constant`. Errors: `ErrNotFound` or `ErrAmbiguous`, argument `text`.
- `FromKey(keyText)`: looks for a constant by its exact key. Input: text. Result: `Constant`. Error: `ErrNotFound`, argument `key_text`.
- `Search(text, out)`: writes into `out` the constants whose key, name or alias holds the text. It stops when `out` is full. Result: the number written (`int`).
- `List()`: all the constants, in table order. Result: `[]Constant`.

### Adjustments of other years

- `CodataYear()`: the year of the main table, 2022. Result: `int`.
- `Years()`: the years that the library has: 2010, 2014 and 2022. Result: `[]int`.
- `ValueIn(c, year)`: the value in the adjustment of that year, in the unit of `Unit`. Result: `float64`. Error: `ErrOutOfRange`, argument `year` or `c`.
- `MeasuredIn(c, year)`: the value with its standard uncertainty in that year. Result: `MeasuredNumber`. Same errors.
- `IsExactIn(c, year)`: true when the constant is exact in that year. Result: `bool`. Same errors.
- `ChangeInSigma(c, fromYear, toYear)`: the change of the value, as a count of standard uncertainties of `fromYear`. No unit. Result: `float64`. Errors: `ErrOutOfRange`, argument `from_year` or `to_year`; also `from_year` when the constant is exact in `fromYear`.

## Number types

The plain functions use `float64`. Each of them that gives a real number also has a form with the ending `F32`. It takes and gives `float32`. The function calculates in double precision, and the result is rounded one time to single precision. A result above the range of `float32` gives `ErrOutOfRange`, argument `result`. `MeasuredInF32` gives a `MeasuredNumberF32`, with the fields `Value` and `StdDev` in `float32`.

```go
h, _ := constants.PlanckF32()
fmt.Println("planck as float32:", h)

m, _ := constants.MeasuredInF32(constants.ConstElectronMass, 2014)
fmt.Println("electron mass in 2014:", m.Value, "+/-", m.StdDev)
```

Output:

```
planck as float32: 6.62607e-34
electron mass in 2014: 9.109383e-31 +/- 1.1e-38
```

The forms are `SpeedOfLightF32`, `PlanckF32`, `ReducedPlanckF32`, `ElementaryChargeF32`, `BoltzmannF32`, `AvogadroF32`, `GasConstantF32`, `GravitationF32`, `ElectronMassF32`, `ProtonMassF32`, `NeutronMassF32`, `AtomicMassConstantF32`, `FineStructureF32`, `VacuumPermittivityF32`, `VacuumPermeabilityF32`, `StefanBoltzmannF32`, `RydbergF32`, `BohrRadiusF32`, `BohrMagnetonF32`, `FaradayF32`, `ValueInF32`, `MeasuredInF32` and `ChangeInSigmaF32`.

Forms that this package does not have:

- The forms for integers and exact ratios (`_ratio`, `_i64`): no function has an integer or ratio input, so no form makes sense.
- The forms of the functions with text, a list or an array (`Find`, `FromKey`, `Search`, `List`, `Years`, `Unit`, `Name`, `Key`) and the batch calls: they give no real number.
- `Value`, `Uncertainty`, `RelativeUncertainty` and `Measured` have no `F32` form: they take a `Constant` and the list of forms gives them none. Use `float32(v)` on the result.

The package has a test with random inputs. When you set `RICEMATH_RANDOM_TABLE` to a table file of random cases with the Rust results, `go test` calls each function of the table that this package has, and compares it with the Rust result and with the plain function. A failed case prints the seed, the function, the inputs and both results. Repeat it with `RICEMATH_RANDOM_SEED=<seed>` when you make the table again. With no variable set, the test prints one line and passes.

## Functions with no Go twin

The Rust batch calls have no Go twin. Go calls the scalar functions directly,
without a C or interpreter boundary to cross for each row. Use a loop over the
input slices and write each result into your output slice. Check the scalar
error for each row.

- `ValueBatch`: Go uses a loop over `Value` to fill the output slice.
- `UncertaintyBatch`: Go uses a loop over `Uncertainty` to fill the output slice.
- `RelativeUncertaintyBatch`: Go uses a loop over `RelativeUncertainty` to fill the output slice.
- `ValueInBatch`: Go uses a loop over `ValueIn` with each constant and year to fill the output slice.
- `ChangeInSigmaBatch`: Go uses a loop over `ChangeInSigma` with each constant and pair of years to fill the output slice.

## Release notes

### 0.1.0

- First release for Go: all the constants of CODATA 2022 with value, uncertainty, unit and exact flag.
- Lookup by key, symbol, name and search.
- The adjustments of 2014 and 2010, and `ChangeInSigma`.
- Errors that carry their kind and the name of the argument.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
