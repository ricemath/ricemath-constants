# PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)




The recommended values of the fundamental physical constants (CODATA), each with its standard
uncertainty, its unit and a flag that says if it is exact. PHP 8.2 or later with the `ffi` extension.
No other package. Licence: MIT OR Apache-2.0.

## What it does

You get a constant by its index (an `int`), its key (`"planck"`), its symbol or its name. The methods are
static members of `RiceMath\Constants\Codata`. They return `float`, `bool`, `string`, `list<int>` and
`Measurement`, a `readonly` class with the properties `value` and `stdDev`. The values of the CODATA 2022
table are the main ones. The adjustments of 2014 and 2010 are there too (`valueIn`, `measuredIn`,
`isExactIn`, `changeInSigma`). Every number is a `float` (a C `double`); the library has no 32-bit
`float` form. The package has no `bulk` or `batch` call: no function takes a column of numbers.

The package calls the C library `ricemath-constants-capi` with the FFI extension of PHP.

## Install

The package is not on a package index. Do these steps:

1. Copy the `php/` folder of the repository into your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-constants-capi`. It makes
   `target/release/libricemath_constants_capi.so` (`.dylib` on macOS, `ricemath_constants_capi.dll` on Windows).
3. Add a Composer path repository to your `composer.json`, then run `composer install`:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/constants": "*"}
}
```

Without Composer, `require 'php/src/autoload.php';` loads the classes.

The loader looks for the library in this order:

1. The file named by the environment variable `RICEMATH_CONSTANTS_LIB`.
2. The folder `php/lib/` of the package.
3. The system search (for example `LD_LIBRARY_PATH`).

When none works, the error names each place that was tried.

### The FFI extension

PHP on the command line allows FFI when `ffi.enable` is `true` or `1` (the default is `preload`, which
allows FFI in a preloaded script only). For a program on the command line, start PHP with
`php -d ffi.enable=1`. For a web server (PHP-FPM or Apache), do not enable FFI for all scripts. Set
`ffi.enable=preload` and name a preload script with `opcache.preload`. The script loads the classes once
when the server starts:

```php
<?php
// preload.php, named by opcache.preload
require '/path/to/project/vendor/autoload.php';
RiceMath\Constants\Loader::ffi();
```

The PHP code of the package runs on PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and prints no message.

## Example

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Constants\Codata;

echo Codata::speedOfLight(), "\n";
$m = Codata::measured(Codata::fromKey('electron_mass'));
printf("%.10E +/- %.1E\n", $m->value, $m->stdDev);
echo Codata::unit(Codata::fromKey('electron_mass')), "\n";
```

Run it:

```text
php -d ffi.enable=1 example.php
```

Output:

```text
299792458
9.1093837139E-31 +/- 2.8E-40
kg
```

## Errors

An input that the library rejects throws `RiceMath\Constants\ConstantsException` (it extends
`RuntimeException`). It has three read-only properties: `kind` (a `RiceMath\Constants\ErrorKind` case:
`InvalidInput`, `Length`, `Overflow`, `NullPointer` or `Internal`), `argument` (the name of the argument)
and `reason` (the rule that failed). The program goes on after the error. A year outside 0 to 65535 and an
index below 0 are rejected too. The same exception tells you that the C library cannot load.

```php
try {
    Codata::valueIn(Codata::fromKey('planck'), 2018);
} catch (ConstantsException $e) {
    echo $e->kind->name, ' ', $e->argument, ' ', $e->reason, "\n";
}
```

Output:

```text
InvalidInput year the library has no adjustment of this year, see `years()`
```

## Numbers with an uncertainty

`measured`, `measuredIn` and the methods with the suffix `U` give a `Measurement`: `$m->value` is the
recommended value and `$m->stdDev` is its standard uncertainty (one sigma), both in the unit of the
constant. The standard deviation of an exact constant is 0.0. For a note on how to use the two numbers,
see [numbers with an uncertainty](../docs/guide/numbers-with-an-uncertainty.md).

## Functions

A constant `$c` is an `int` index. `find` takes a key, a symbol or a name. The units are those of `unit`
(SI, for example `m s-1`). An exact constant has uncertainty 0. The 20 named methods (from `speedOfLight`
to `faraday`) have a form with the suffix `U` that returns `Measurement`. A year is a whole number from 0
to 65535. The library has no `float` form and no `bulk` or `batch` call, so each function has one line.

| Call | Returns | What it does |
|---|---|---|
| `Codata::value(int $c)` | `float` | The value of constant `$c`, in its unit (see `Codata::unit`). |
| `Codata::uncertainty(int $c)` | `float` | The standard uncertainty of `$c`, in its unit. It is 0.0 for an exact constant. |
| `Codata::relativeUncertainty(int $c)` | `float` | The relative standard uncertainty of `$c`. It has no unit. |
| `Codata::unit(int $c)` | `string` | The unit of `$c` as text, for example `m s-1`. A number with no unit gives `1`. |
| `Codata::isExact(int $c)` | `bool` | Is true when `$c` is exact (no uncertainty). |
| `Codata::measured(int $c)` | `Measurement` | The value and the standard uncertainty of `$c`, in its unit. |
| `Codata::name(int $c)` | `string` | The name of `$c` in plain words. |
| `Codata::key(int $c)` | `string` | The key of `$c` in snake case. |
| `Codata::find(string $text)` | `int` | The index of the constant that matches `$text` (key, symbol or name). |
| `Codata::fromKey(string $text)` | `int` | The index of the constant with this exact key (case-sensitive). |
| `Codata::search(string $text)` | `list<int>` (array) | The indexes of the constants that match `$text`. An empty text matches all. |
| `Codata::list()` | `list<int>` (array) | The indexes of all constants, in the order of the table. |
| `Codata::codataYear()` | `int` | The year of the CODATA adjustment of the main table. |
| `Codata::years()` | `list<int>` (array) | The years of the adjustments that the library has, from the oldest. |
| `Codata::valueIn(int $c, int $year)` | `float` | The value of `$c` in the adjustment of `$year`, in its unit. |
| `Codata::measuredIn(int $c, int $year)` | `Measurement` | The value and standard uncertainty of `$c` in the adjustment of `$year`. |
| `Codata::isExactIn(int $c, int $year)` | `bool` | Is true when `$c` is exact in the adjustment of `$year`. |
| `Codata::changeInSigma(int $c, int $fromYear, int $toYear)` | `float` | The change of `$c` between two adjustments, in units of the earlier standard uncertainty. |
| `Codata::speedOfLight()` | `float` | The value of the speed of light in vacuum, in m s-1. |
| `Codata::speedOfLightU()` | `Measurement` | The value and standard uncertainty of the speed of light in vacuum, both in m s-1. |
| `Codata::planck()` | `float` | The value of the Planck constant, in J Hz-1. |
| `Codata::planckU()` | `Measurement` | The value and standard uncertainty of the Planck constant, both in J Hz-1. |
| `Codata::reducedPlanck()` | `float` | The value of the reduced Planck constant, in Js. |
| `Codata::reducedPlanckU()` | `Measurement` | The value and standard uncertainty of the reduced Planck constant, both in Js. |
| `Codata::elementaryCharge()` | `float` | The value of the elementary charge, in C. |
| `Codata::elementaryChargeU()` | `Measurement` | The value and standard uncertainty of the elementary charge, both in C. |
| `Codata::boltzmann()` | `float` | The value of the Boltzmann constant, in J K-1. |
| `Codata::boltzmannU()` | `Measurement` | The value and standard uncertainty of the Boltzmann constant, both in J K-1. |
| `Codata::avogadro()` | `float` | The value of the Avogadro constant, in mol-1. |
| `Codata::avogadroU()` | `Measurement` | The value and standard uncertainty of the Avogadro constant, both in mol-1. |
| `Codata::gasConstant()` | `float` | The value of the molar gas constant, in J mol-1 K-1. |
| `Codata::gasConstantU()` | `Measurement` | The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. |
| `Codata::gravitation()` | `float` | The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. |
| `Codata::gravitationU()` | `Measurement` | The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. |
| `Codata::electronMass()` | `float` | The value of the electron mass, in kg. |
| `Codata::electronMassU()` | `Measurement` | The value and standard uncertainty of the electron mass, both in kg. |
| `Codata::protonMass()` | `float` | The value of the proton mass, in kg. |
| `Codata::protonMassU()` | `Measurement` | The value and standard uncertainty of the proton mass, both in kg. |
| `Codata::neutronMass()` | `float` | The value of the neutron mass, in kg. |
| `Codata::neutronMassU()` | `Measurement` | The value and standard uncertainty of the neutron mass, both in kg. |
| `Codata::atomicMassConstant()` | `float` | The value of the atomic mass constant, in kg. |
| `Codata::atomicMassConstantU()` | `Measurement` | The value and standard uncertainty of the atomic mass constant, both in kg. |
| `Codata::fineStructure()` | `float` | The value of the fine-structure constant, in 1. |
| `Codata::fineStructureU()` | `Measurement` | The value and standard uncertainty of the fine-structure constant, both in 1. |
| `Codata::vacuumPermittivity()` | `float` | The value of the vacuum electric permittivity, in F m-1. |
| `Codata::vacuumPermittivityU()` | `Measurement` | The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. |
| `Codata::vacuumPermeability()` | `float` | The value of the vacuum magnetic permeability, in N A-2. |
| `Codata::vacuumPermeabilityU()` | `Measurement` | The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. |
| `Codata::stefanBoltzmann()` | `float` | The value of the Stefan-Boltzmann constant, in W m-2 K-4. |
| `Codata::stefanBoltzmannU()` | `Measurement` | The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. |
| `Codata::rydberg()` | `float` | The value of the Rydberg constant, in m-1. |
| `Codata::rydbergU()` | `Measurement` | The value and standard uncertainty of the Rydberg constant, both in m-1. |
| `Codata::bohrRadius()` | `float` | The value of the Bohr radius, in m. |
| `Codata::bohrRadiusU()` | `Measurement` | The value and standard uncertainty of the Bohr radius, both in m. |
| `Codata::bohrMagneton()` | `float` | The value of the Bohr magneton, in J T-1. |
| `Codata::bohrMagnetonU()` | `Measurement` | The value and standard uncertainty of the Bohr magneton, both in J T-1. |
| `Codata::faraday()` | `float` | The value of the Faraday constant, in C mol-1. |
| `Codata::faradayU()` | `Measurement` | The value and standard uncertainty of the Faraday constant, both in C mol-1. |

## Functions with no PHP method

- `value_batch`: Use Codata::value in a PHP loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `uncertainty_batch`: Use Codata::uncertainty in a PHP loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `relative_uncertainty_batch`: Use Codata::relativeUncertainty in a PHP loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `value_in_batch`: Use Codata::valueIn in a PHP loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.
- `change_in_sigma_batch`: Use Codata::changeInSigma in a PHP loop over rows; this package returns scalar results rather than accepting caller-owned batch output buffers.

## Release notes

- 0.1.0: first release. CODATA 2022 values, the 2014 and 2010 adjustments, search by key, symbol or name.

## C number forms

The forms of this language come with its own task.

`speed_of_light_f32`, `planck_f32`, `reduced_planck_f32`, `elementary_charge_f32`, `boltzmann_f32`, `avogadro_f32`, `gas_constant_f32`, `gravitation_f32`, `electron_mass_f32`, `proton_mass_f32`, `neutron_mass_f32`, `atomic_mass_constant_f32`, `fine_structure_f32`, `vacuum_permittivity_f32`, `vacuum_permeability_f32`, `stefan_boltzmann_f32`, `rydberg_f32`, `bohr_radius_f32`, `bohr_magneton_f32`, `faraday_f32`, `value_in_f32`, `measured_in_f32`, `change_in_sigma_f32` are not exposed by this package.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
