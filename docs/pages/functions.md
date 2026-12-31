# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md)







Each function takes a `Constant`. No input makes a function panic. Doc tests run the examples. For the value with its standard deviation, see [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

## Number types

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time. The form `name_u` takes measured numbers and gives a `Measured` with its value and its standard deviation. The form `name_ratio` takes integers and exact ratios. Its result is exact only when the function has a formula of `+`, `-`, `*` and `/` and whole powers; otherwise it rounds the result one time. An integer of 64 bits that `f64` cannot hold is an error, not a rounded number. The file `docs/number-forms.tsv` has the list of which function has which form, and why a form is missing.

Examples, with their output in a comment:

```rust
let c = ricemath_constants::speed_of_light(); // 299792458
let single = ricemath_constants::speed_of_light_f32(); // 299792450, rounded one time
let measured = ricemath_constants::speed_of_light_u(); // value 299792458, standard deviation 0
```

No function in this release has the `_ratio` form yet; the list shows the functions when it has.

## `value`

`pub fn value(c: Constant) -> f64`

The recommended value of a constant, in the unit of `unit`.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `value(Constant::SpeedOfLight) == 299792458.0`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#value](../methods/lib.md#value)

## `uncertainty`

`pub fn uncertainty(c: Constant) -> f64`

The standard uncertainty, in the unit of `unit`; 0 when exact.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `uncertainty(Constant::Planck) == 0.0`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#uncertainty](../methods/lib.md#uncertainty)

## `relative_uncertainty`

`pub fn relative_uncertainty(c: Constant) -> f64`

uncertainty / |value|, no unit; 0 when exact.

- Units: none (a ratio). Valid range: any `Constant`. Errors: none.
- Example (tested): `relative_uncertainty(Constant::FineStructureConstant) is about 1.6e-10`
- Sources: defined by this library; method: [lib.md#relative_uncertainty](../methods/lib.md#relative_uncertainty)

## `unit`

`pub fn unit(c: Constant) -> &'static str`

The unit as the document prints it in ASCII; `1` when the number has no unit.

- Units: none (the text is the unit). Valid range: any `Constant`. Errors: none.
- Example (tested): `unit(Constant::SpeedOfLight) == "m s-1"`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#unit](../methods/lib.md#unit)

## `is_exact`

`pub fn is_exact(c: Constant) -> bool`

True when the constant has no uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `is_exact(Constant::BoltzmannConstant) is true`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#is_exact](../methods/lib.md#is_exact)

## `measured`

`pub fn measured(c: Constant) -> Measured<f64>`

The value with its standard uncertainty, for a calculation with uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `measured(Constant::ElectronMass).std_dev() > 0.0`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#measured](../methods/lib.md#measured)

## `name`

`pub fn name(c: Constant) -> &'static str`

The name in plain words.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `name(Constant::SpeedOfLight) == "speed of light in vacuum"`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#name](../methods/lib.md#name)

## `key`

`pub fn key(c: Constant) -> &'static str`

The key in snake case, as in spec/constants.tsv.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `key(Constant::SpeedOfLight) == "speed_of_light"`
- Sources: defined by this library; method: [lib.md#key](../methods/lib.md#key)

## Types

`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`, `UncertainError`, `Propagated`, `Budget` follow spec/uncertainty.md. The types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are shared by the ricemath libraries (`ricemath-core`). `Measured::new` returns the shared error with `BadStdDev` for a negative, infinite or NaN standard deviation.

## `Measured::new`, `Measured::exact`, `Measured::value`, `Measured::std_dev`

`pub fn new(value: f64, std_dev: f64) -> Result<Measured<f64>, UncertainError>`
`pub const fn exact(value: f64) -> Measured<f64>`
`pub const fn value(&self) -> f64`
`pub const fn std_dev(&self) -> f64`

A value with its standard deviation. `exact` has a standard deviation of 0.

- Units: those of the value; the standard deviation has the same unit. Valid range: `std_dev` is 0 or more and finite.
  Errors: `new` gives `UncertainError::BadStdDev` for a negative, infinite or NaN `std_dev`; the other three have none.
- Example (tested): `Measured::exact(1.0).std_dev() == 0.0`

## `speed_of_light`

`pub const fn speed_of_light() -> f64`

The SI value of the speed of light, in m s-1. `speed_of_light_u()` gives a `Measured`.

- Units: m s-1. Valid range: no argument. Errors: none.
- Example (tested): `speed_of_light() == value(Constant::SpeedOfLight)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#speed_of_light](../methods/named.md#speed_of_light)

## `planck`

`pub const fn planck() -> f64`

The SI value of the planck, in J Hz-1. `planck_u()` gives a `Measured`.

- Units: J Hz-1. Valid range: no argument. Errors: none.
- Example (tested): `planck() == value(Constant::Planck)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#planck](../methods/named.md#planck)

## `reduced_planck`

`pub const fn reduced_planck() -> f64`

The SI value of the hbar, in J s. `reduced_planck_u()` gives a `Measured`.

- Units: J s. Valid range: no argument. Errors: none.
- Example (tested): `reduced_planck() == value(Constant::Hbar)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#reduced_planck](../methods/named.md#reduced_planck)

## `elementary_charge`

`pub const fn elementary_charge() -> f64`

The SI value of the elementary charge, in C. `elementary_charge_u()` gives a `Measured`.

- Units: C. Valid range: no argument. Errors: none.
- Example (tested): `elementary_charge() == value(Constant::ElementaryCharge)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#elementary_charge](../methods/named.md#elementary_charge)

## `boltzmann`

`pub const fn boltzmann() -> f64`

The SI value of the boltzmann constant, in J K-1. `boltzmann_u()` gives a `Measured`.

- Units: J K-1. Valid range: no argument. Errors: none.
- Example (tested): `boltzmann() == value(Constant::BoltzmannConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#boltzmann](../methods/named.md#boltzmann)

## `avogadro`

`pub const fn avogadro() -> f64`

The SI value of the avogadro constant, in mol-1. `avogadro_u()` gives a `Measured`.

- Units: mol-1. Valid range: no argument. Errors: none.
- Example (tested): `avogadro() == value(Constant::AvogadroConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#avogadro](../methods/named.md#avogadro)

## `gas_constant`

`pub const fn gas_constant() -> f64`

The SI value of the molar gas constant, in J mol-1 K-1. `gas_constant_u()` gives a `Measured`.

- Units: J mol-1 K-1. Valid range: no argument. Errors: none.
- Example (tested): `gas_constant() == value(Constant::MolarGasConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#gas_constant](../methods/named.md#gas_constant)

## `gravitation`

`pub const fn gravitation() -> f64`

The SI value of the newtonian gravitation, in m3 kg-1 s-2. `gravitation_u()` gives a `Measured`.

- Units: m3 kg-1 s-2. Valid range: no argument. Errors: none.
- Example (tested): `gravitation() == value(Constant::NewtonianGravitation)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#gravitation](../methods/named.md#gravitation)

## `electron_mass`

`pub const fn electron_mass() -> f64`

The SI value of the electron mass, in kg. `electron_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `electron_mass() == value(Constant::ElectronMass)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#electron_mass](../methods/named.md#electron_mass)

## `proton_mass`

`pub const fn proton_mass() -> f64`

The SI value of the proton mass, in kg. `proton_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `proton_mass() == value(Constant::ProtonMass)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#proton_mass](../methods/named.md#proton_mass)

## `neutron_mass`

`pub const fn neutron_mass() -> f64`

The SI value of the neutron mass, in kg. `neutron_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `neutron_mass() == value(Constant::NeutronMass)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#neutron_mass](../methods/named.md#neutron_mass)

## `atomic_mass_constant`

`pub const fn atomic_mass_constant() -> f64`

The SI value of the atomic mass constant, in kg. `atomic_mass_constant_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `atomic_mass_constant() == value(Constant::AtomicMassConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#atomic_mass_constant](../methods/named.md#atomic_mass_constant)

## `fine_structure`

`pub const fn fine_structure() -> f64`

The SI value of the fine structure constant, in 1. `fine_structure_u()` gives a `Measured`.

- Units: 1. Valid range: no argument. Errors: none.
- Example (tested): `fine_structure() == value(Constant::FineStructureConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#fine_structure](../methods/named.md#fine_structure)

## `vacuum_permittivity`

`pub const fn vacuum_permittivity() -> f64`

The SI value of the epsilon 0, in F m-1. `vacuum_permittivity_u()` gives a `Measured`.

- Units: F m-1. Valid range: no argument. Errors: none.
- Example (tested): `vacuum_permittivity() == value(Constant::Epsilon0)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#vacuum_permittivity](../methods/named.md#vacuum_permittivity)

## `vacuum_permeability`

`pub const fn vacuum_permeability() -> f64`

The SI value of the mu 0, in N A-2. `vacuum_permeability_u()` gives a `Measured`.

- Units: N A-2. Valid range: no argument. Errors: none.
- Example (tested): `vacuum_permeability() == value(Constant::Mu0)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#vacuum_permeability](../methods/named.md#vacuum_permeability)

## `stefan_boltzmann`

`pub const fn stefan_boltzmann() -> f64`

The SI value of the stefan boltzmann constant, in W m-2 K-4. `stefan_boltzmann_u()` gives a `Measured`.

- Units: W m-2 K-4. Valid range: no argument. Errors: none.
- Example (tested): `stefan_boltzmann() == value(Constant::StefanBoltzmannConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#stefan_boltzmann](../methods/named.md#stefan_boltzmann)

## `rydberg`

`pub const fn rydberg() -> f64`

The SI value of the rydberg constant, in m-1. `rydberg_u()` gives a `Measured`.

- Units: m-1. Valid range: no argument. Errors: none.
- Example (tested): `rydberg() == value(Constant::RydbergConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#rydberg](../methods/named.md#rydberg)

## `bohr_radius`

`pub const fn bohr_radius() -> f64`

The SI value of the bohr radius, in m. `bohr_radius_u()` gives a `Measured`.

- Units: m. Valid range: no argument. Errors: none.
- Example (tested): `bohr_radius() == value(Constant::BohrRadius)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#bohr_radius](../methods/named.md#bohr_radius)

## `bohr_magneton`

`pub const fn bohr_magneton() -> f64`

The SI value of the bohr magneton, in J T-1. `bohr_magneton_u()` gives a `Measured`.

- Units: J T-1. Valid range: no argument. Errors: none.
- Example (tested): `bohr_magneton() == value(Constant::BohrMagneton)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#bohr_magneton](../methods/named.md#bohr_magneton)

## `faraday`

`pub const fn faraday() -> f64`

The SI value of the faraday constant, in C mol-1. `faraday_u()` gives a `Measured`.

- Units: C mol-1. Valid range: no argument. Errors: none.
- Example (tested): `faraday() == value(Constant::FaradayConstant)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#faraday](../methods/named.md#faraday)

## `find`

`pub fn find(text: &str) -> Result<Constant, LookupError<'_>>`

Exact key, then symbol, then name, without regard to case.

- Units: none. Valid range: any text. Errors: `LookupError` names the text.
- Example (tested): `find("c") == Ok(Constant::SpeedOfLight)`
- Sources: defined by this library; method: [lookup.md#find](../methods/lookup.md#find)

## `from_key`

`pub fn from_key(key_text: &str) -> Result<Constant, LookupError<'_>>`

Exact key.

- Units: none. Valid range: any text. Errors: `LookupError` names the text.
- Example (tested): `from_key("planck") == Ok(Constant::Planck)`
- Sources: defined by this library; method: [lookup.md#from_key](../methods/lookup.md#from_key)

## `search`

`pub fn search(text: &str, out: &mut [Constant]) -> usize`

Writes matches into `out`; gives their number.

- Units: none. Valid range: any text and any `out` (an empty `out` gives 0). Errors: none; the number is at most `out.len()`.
- Example (tested): `search("neutron mass", &mut out) >= 1`
- Sources: defined by this library; method: [lookup.md#search](../methods/lookup.md#search)

## `list`

`pub fn list() -> impl Iterator<Item = Constant>`

All constants.

- Units: none. Valid range: no argument. Errors: none.
- Example (tested): `list().count() == 226`
- Sources: defined by this library; method: [lookup.md#list](../methods/lookup.md#list)

## `codata_year`

`pub const fn codata_year() -> u16`

The CODATA year.

- Units: none (a year). Valid range: no argument. Errors: none.
- Example (tested): `codata_year() == 2022`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lookup.md#codata_year](../methods/lookup.md#codata_year)

## Earlier adjustments

The library has the CODATA adjustments of 2010, 2014 and 2022. The 2018 adjustment is not in the library.
The inputs are a constant and a year, not a measured real number, so these functions have no `_u`, `_propagate` or `_with` form;
`measured_in` gives the value with its standard uncertainty. A year that the library does not have, and a constant that a
year does not have, give `Error::OutOfRange` that names `year` (or `from_year`, `to_year`) or `c`.

## `value_in`

`pub fn value_in(c: Constant, year: u16) -> Result<f64, Error>`

The value of a constant in the adjustment of `year`.

- Units: see `unit`. Valid range: `year` in `years()`; `c` in that adjustment. Errors: `OutOfRange` names `year` or `c`.
- Example (tested): `value_in(Constant::Planck, 2014) == Ok(6.62607004e-34)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#value_in](../methods/years.md#value_in)

## `measured_in`

`pub fn measured_in(c: Constant, year: u16) -> Result<Measured<f64>, Error>`

The value and standard uncertainty of a constant in the adjustment of `year`.

- Units: see `unit`. Valid range: as `value_in`. Errors: as `value_in`.
- Example (tested): `measured_in(Constant::Planck, 2014)?.std_dev() == 8.1e-42`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#measured_in](../methods/years.md#measured_in)

## `is_exact_in`

`pub fn is_exact_in(c: Constant, year: u16) -> Result<bool, Error>`

True when the constant is exact in that adjustment (the Planck constant is not exact in 2014 and exact in 2022).

- Units: none. Valid range: as `value_in`. Errors: as `value_in`.
- Example (tested): `is_exact_in(Constant::Planck, 2014) == Ok(false)`
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#is_exact_in](../methods/years.md#is_exact_in)

## `years`

`pub fn years() -> &'static [u16]`

The years of the adjustments that the library has.

- Units: none. Valid range: none. Errors: none.
- Example (tested): `years() == [2010, 2014, 2022]`
- Sources: defined by this library; method: [years.md#years](../methods/years.md#years)

## `change_in_sigma`

`pub fn change_in_sigma(c: Constant, from_year: u16, to_year: u16) -> Result<f64, Error>`

(value in `to_year` - value in `from_year`) / uncertainty in `from_year`.

- Units: none (a count of standard uncertainties). Valid range: both years in `years()`; `c` in both; `c` not exact in `from_year`.
  Errors: `OutOfRange` names `from_year`, `to_year` or `c`; an exact `from_year` value names `from_year`.
- Example (tested): `change_in_sigma(Constant::Planck, 2010, 2014)` is finite
- Sources: defined by this library; method: [years.md#change_in_sigma](../methods/years.md#change_in_sigma)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
