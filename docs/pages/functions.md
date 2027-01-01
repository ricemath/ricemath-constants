# Functions

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)








## In plain words

This library gives the recommended values of [physical constants](https://en.wikipedia.org/wiki/Physical_constant).
It keeps each value with its <abbr title="The stated spread of a measured value, expressed as a standard deviation.">standard uncertainty</abbr>, its [unit](https://en.wikipedia.org/wiki/Unit_of_measurement) and whether it is <abbr title="A value with no measurement uncertainty.">exact</abbr>.

**What you can do with it:**

- Get a number with [`value`](#value) or a named call such as [`speed_of_light`](#speed_of_light).
- Carry a value and its uncertainty together with [`measured`](#measured).
- Find a constant from text with [`find`](#find) or [`search`](#search).
- Label a result with [`name`](#name) and [`unit`](#unit).
- Check whether a constant is exact with [`is_exact`](#is_exact).
- Compare published sets of values, called <abbr title="A published set of recommended constant values and their uncertainties.">adjustments</abbr>, with [`value_in`](#value_in) and [`change_in_sigma`](#change_in_sigma).

**Who uses it:**

- Physicists need constants and their uncertainties for calculations from measurements.
- Engineers need units beside values to check a calculation's inputs.
- Science teachers need to show why some constants are exact and others have uncertainty.
- Research software developers need to select the same adjustment when repeating a calculation.

**Main topics:**

- [Physical constants](https://en.wikipedia.org/wiki/Physical_constant) are the quantities that these calls retrieve.
- [Measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) describes the uncertainty carried with a value.
- [International System of Units](https://en.wikipedia.org/wiki/International_System_of_Units) (SI) provides the units used by the tables.
- [CODATA](https://en.wikipedia.org/wiki/CODATA) publishes the adjustments available through the year calls.
- [Searching](https://en.wikipedia.org/wiki/Search_algorithm) turns text into the constant used by the value calls.

## Words to know

The links here are reading aids, not sources for the table values.

- **Physical constant:** A [physical constant](https://en.wikipedia.org/wiki/Physical_constant) is a quantity used in the laws of physics whose value does not change within those laws.
- **CODATA:** [CODATA](https://en.wikipedia.org/wiki/CODATA) is the Committee on Data of the International Science Council, which recommends the constant values used here.
- **Adjustment:** A [CODATA adjustment](https://en.wikipedia.org/wiki/CODATA) is a published set of recommended values and uncertainties identified by a year.
- **Unit and SI:** A [unit](https://en.wikipedia.org/wiki/Unit_of_measurement) says what quantity a number measures, and [SI](https://en.wikipedia.org/wiki/International_System_of_Units) is the unit system used here.
- **Standard uncertainty and standard deviation:** [Standard uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) expresses the stated spread of a measured value as a [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) in the value's unit.
- **Relative uncertainty:** [Relative uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty) compares a standard uncertainty with the size of the value and has no unit.
- **Exact:** An [exact value](https://en.wikipedia.org/wiki/Measurement_uncertainty) has no measurement uncertainty, although a computer may round its stored number.
- **Ratio and fraction:** A [ratio](https://en.wikipedia.org/wiki/Ratio) compares quantities by division, and a [fraction](https://en.wikipedia.org/wiki/Fraction) writes a number as one integer divided by another.
- **Integer:** An [integer](https://en.wikipedia.org/wiki/Integer) is a whole number, which the year calls use instead of a measured number.
- **Dimensionless:** A [dimensionless quantity](https://en.wikipedia.org/wiki/Dimensionless_quantity) has no physical unit.
- **Floating point, `f64` and `f32`:** [Floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic) stores a number with finite precision, using [double precision](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) for `f64` and [single precision](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) for `f32`.
- **Rounding:** [Rounding](https://en.wikipedia.org/wiki/Rounding) selects a representable number when the exact result cannot be stored.
- **NaN and infinity:** [NaN](https://en.wikipedia.org/wiki/NaN) marks an invalid numerical result, while [infinity](https://en.wikipedia.org/wiki/Infinity) is not a finite number.
- **Key and snake case:** A [key](https://en.wikipedia.org/wiki/Unique_key) identifies an entry, and [snake case](https://en.wikipedia.org/wiki/Snake_case) separates words with underscores.
- **Symbol and ASCII:** A [symbol](https://en.wikipedia.org/wiki/Mathematical_notation) is a short written name, and [ASCII](https://en.wikipedia.org/wiki/ASCII) is the character set used for the unit strings.
- **Case-sensitive:** A [case-sensitive](https://en.wikipedia.org/wiki/Case_sensitivity) match treats upper-case and lower-case letters as different.
- **Enumeration and `Constant`:** An [enumeration](https://en.wikipedia.org/wiki/Enumerated_type) is a type with named choices, such as each constant in `Constant`.
- **Boolean:** A [Boolean](https://en.wikipedia.org/wiki/Boolean_data_type) result is either true or false.
- **Iterator and slice:** An [iterator](https://en.wikipedia.org/wiki/Iterator) visits entries in turn, while a [slice](https://en.wikipedia.org/wiki/Array_slicing) borrows a sequence such as the caller's output buffer.
- **Result, error and panic:** [Rust error handling](https://en.wikipedia.org/wiki/Rust_(programming_language)) uses `Result` to return success or an error, while a panic interrupts normal execution.
- **Measured value:** A [measured value](https://en.wikipedia.org/wiki/Measurement) pairs a number with its standard uncertainty in `Measured`.
- **Propagation, gradient and correlation:** [Uncertainty propagation](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) carries input uncertainty through a calculation using its [gradient](https://en.wikipedia.org/wiki/Gradient) and any [correlation](https://en.wikipedia.org/wiki/Correlation) between inputs.
- **Uncertainty budget:** An [uncertainty budget](https://en.wikipedia.org/wiki/Measurement_uncertainty) separates the contributions to a result's uncertainty.
- **Sigma:** [Sigma in a standard score](https://en.wikipedia.org/wiki/Standard_score) denotes the standard deviation used to express a change without a unit.
- **Speed of light:** The [speed of light](https://en.wikipedia.org/wiki/Speed_of_light) describes how fast light travels in a vacuum.
- **Planck constant and reduced Planck constant:** The [Planck constant](https://en.wikipedia.org/wiki/Planck_constant) relates a [light quantum](https://en.wikipedia.org/wiki/Photon)'s energy to its frequency, and its reduced form is used with [angular frequency](https://en.wikipedia.org/wiki/Angular_frequency).
- **Elementary charge:** The [elementary charge](https://en.wikipedia.org/wiki/Elementary_charge) is the size of a proton's electric charge.
- **Boltzmann constant:** The [Boltzmann constant](https://en.wikipedia.org/wiki/Boltzmann_constant) relates temperature to an energy scale.
- **Avogadro constant and mole:** The [Avogadro constant](https://en.wikipedia.org/wiki/Avogadro_constant) gives the number of specified entities in a [mole](https://en.wikipedia.org/wiki/Mole_(unit)).
- **Molar gas constant:** The [gas constant](https://en.wikipedia.org/wiki/Gas_constant) relates energy per mole to temperature in the ideal gas law.
- **Gravitational constant:** The [gravitational constant](https://en.wikipedia.org/wiki/Gravitational_constant) sets the strength of Newtonian gravity.
- **Electron, proton and neutron mass:** The masses of the [electron](https://en.wikipedia.org/wiki/Electron), [proton](https://en.wikipedia.org/wiki/Proton) and [neutron](https://en.wikipedia.org/wiki/Neutron) describe how much mass each particle has.
- **Atomic mass constant:** The [atomic mass constant](https://en.wikipedia.org/wiki/Atomic_mass_constant) is the mass scale used to compare atomic masses.
- **Fine-structure constant:** The [fine-structure constant](https://en.wikipedia.org/wiki/Fine-structure_constant) describes the strength of the [electromagnetic interaction](https://en.wikipedia.org/wiki/Electromagnetism) without a unit.
- **Vacuum permittivity and permeability:** [Vacuum permittivity](https://en.wikipedia.org/wiki/Vacuum_permittivity) and [vacuum permeability](https://en.wikipedia.org/wiki/Vacuum_permeability) describe the electric and magnetic constants of empty space.
- **Stefan–Boltzmann constant:** The [Stefan–Boltzmann constant](https://en.wikipedia.org/wiki/Stefan%E2%80%93Boltzmann_constant) relates temperature to the power radiated per area by an ideal thermal emitter.
- **Rydberg constant:** The [Rydberg constant](https://en.wikipedia.org/wiki/Rydberg_constant) sets a scale for atomic spectral lines.
- **Bohr radius:** The [Bohr radius](https://en.wikipedia.org/wiki/Bohr_radius) sets a length scale for the hydrogen atom.
- **Bohr magneton:** The [Bohr magneton](https://en.wikipedia.org/wiki/Bohr_magneton) is a scale for an electron's [magnetic moment](https://en.wikipedia.org/wiki/Magnetic_moment).
- **Faraday constant:** The [Faraday constant](https://en.wikipedia.org/wiki/Faraday_constant) gives the electric charge per mole of elementary charges.

## How the parts fit together

- **Choose a constant:** Use [`from_key`](#from_key) for a stored key, [`find`](#find) for a key, symbol or name, or [`search`](#search) for partial text; [`list`](#list) visits every constant instead.
- **Read its fields:** Pass the returned `Constant` to [`value`](#value), [`uncertainty`](#uncertainty), [`unit`](#unit), [`name`](#name) or [`is_exact`](#is_exact); [`key`](#key) gives a key that [`from_key`](#from_key) accepts later.
- **Keep uncertainty:** Use [`measured`](#measured) in place of separate value and uncertainty calls; [`relative_uncertainty`](#relative_uncertainty) gives a unit-free comparison instead.
- **Use a familiar name:** Calls from [`speed_of_light`](#speed_of_light) through [`faraday`](#faraday) give selected constants without lookup; each section names its `_u` form for a measured value.
- **Choose an adjustment:** Read [`years`](#years), then call [`value_in`](#value_in), [`measured_in`](#measured_in) or [`is_exact_in`](#is_exact_in) for that year; [`codata_year`](#codata_year) identifies the default adjustment.
- **Compare adjustments:** Call [`change_in_sigma`](#change_in_sigma) after choosing years; it uses the uncertainty of the starting adjustment, rather than combining the uncertainties of both adjustments.

![A call map from text lookup to a Constant, then to values, labels or a chosen adjustment](../images/constants-call-map.svg)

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

**How it fits:** After [`find`](#find) or [`from_key`](#from_key), pass the constant here and use [`unit`](#unit) to label the result. Use [`measured`](#measured) instead to retain its uncertainty.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#value](../methods/lib.md#value)

## `uncertainty`

`pub fn uncertainty(c: Constant) -> f64`

The standard uncertainty, in the unit of `unit`; 0 when exact.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `uncertainty(Constant::Planck) == 0.0`

**How it fits:** Read this alongside [`value`](#value) in the same unit, or use [`measured`](#measured) to keep them together. Use [`relative_uncertainty`](#relative_uncertainty) for a comparison without a unit.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#uncertainty](../methods/lib.md#uncertainty)

## `relative_uncertainty`

`pub fn relative_uncertainty(c: Constant) -> f64`

uncertainty / |value|, no unit; 0 when exact.

- Units: none (a ratio). Valid range: any `Constant`. Errors: none.
- Example (tested): `relative_uncertainty(Constant::FineStructureConstant) is about 1.6e-10`

**How it fits:** Use this instead of [`uncertainty`](#uncertainty) when comparing uncertainty across constants with different units. [`measured`](#measured) retains the uncertainty in the value’s own unit.
- Sources: defined by this library; method: [lib.md#relative_uncertainty](../methods/lib.md#relative_uncertainty)

## `unit`

`pub fn unit(c: Constant) -> &'static str`

The unit as the document prints it in ASCII; `1` when the number has no unit.

- Units: none (the text is the unit). Valid range: any `Constant`. Errors: none.
- Example (tested): `unit(Constant::SpeedOfLight) == "m s-1"`

**How it fits:** Use this after [`value`](#value) or [`value_in`](#value_in) to label the number. Pair it with [`name`](#name) for a readable result.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#unit](../methods/lib.md#unit)

## `is_exact`

`pub fn is_exact(c: Constant) -> bool`

True when the constant has no uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `is_exact(Constant::BoltzmannConstant) is true`

**How it fits:** Check this before deciding whether [`uncertainty`](#uncertainty) contributes to a calculation. Use [`is_exact_in`](#is_exact_in) when the adjustment year matters.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#is_exact](../methods/lib.md#is_exact)

## `measured`

`pub fn measured(c: Constant) -> Measured<f64>`

The value with its standard uncertainty, for a calculation with uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `measured(Constant::ElectronMass).std_dev() > 0.0`

**How it fits:** Use this in place of separate [`value`](#value) and [`uncertainty`](#uncertainty) calls. Read its fields with the [`Measured` accessors](#measurednew-measuredexact-measuredvalue-measuredstd_dev), or use [`measured_in`](#measured_in) for a chosen year.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#measured](../methods/lib.md#measured)

## `name`

`pub fn name(c: Constant) -> &'static str`

The name in plain words.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `name(Constant::SpeedOfLight) == "speed of light in vacuum"`

**How it fits:** Use this after [`find`](#find) or [`search`](#search) to label a match. Use [`key`](#key) instead when saving its identifier for later lookup.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [lib.md#name](../methods/lib.md#name)

## `key`

`pub fn key(c: Constant) -> &'static str`

The key in snake case, as in spec/constants.tsv.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `key(Constant::SpeedOfLight) == "speed_of_light"`

**How it fits:** Save this text and pass it to [`from_key`](#from_key) to recover the constant. Use [`name`](#name) for a label intended for readers.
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

**How it fits:** Use these methods to build or inspect a measured number. [`measured`](#measured) and [`measured_in`](#measured_in) already return that number with the table’s uncertainty.

## `speed_of_light`

`pub const fn speed_of_light() -> f64`

The SI value of the speed of light, in m s-1. `speed_of_light_u()` gives a `Measured`.

- Units: m s-1. Valid range: no argument. Errors: none.
- Example (tested): `speed_of_light() == value(Constant::SpeedOfLight)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `speed_of_light_u()` keeps its uncertainty. See [`vacuum_permittivity`](#vacuum_permittivity) for electric and magnetic constants.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#speed_of_light](../methods/named.md#speed_of_light)

## `planck`

`pub const fn planck() -> f64`

The SI value of the planck, in J Hz-1. `planck_u()` gives a `Measured`.

- Units: J Hz-1. Valid range: no argument. Errors: none.
- Example (tested): `planck() == value(Constant::Planck)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `planck_u()` keeps its uncertainty. See [`reduced_planck`](#reduced_planck) for calculations written with angular frequency.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#planck](../methods/named.md#planck)

## `reduced_planck`

`pub const fn reduced_planck() -> f64`

The SI value of the hbar, in J s. `reduced_planck_u()` gives a `Measured`.

- Units: J s. Valid range: no argument. Errors: none.
- Example (tested): `reduced_planck() == value(Constant::Hbar)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `reduced_planck_u()` keeps its uncertainty. See [`planck`](#planck) for calculations written with ordinary frequency.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#reduced_planck](../methods/named.md#reduced_planck)

## `elementary_charge`

`pub const fn elementary_charge() -> f64`

The SI value of the elementary charge, in C. `elementary_charge_u()` gives a `Measured`.

- Units: C. Valid range: no argument. Errors: none.
- Example (tested): `elementary_charge() == value(Constant::ElementaryCharge)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `elementary_charge_u()` keeps its uncertainty. See [`faraday`](#faraday) for charge per mole.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#elementary_charge](../methods/named.md#elementary_charge)

## `boltzmann`

`pub const fn boltzmann() -> f64`

The SI value of the boltzmann constant, in J K-1. `boltzmann_u()` gives a `Measured`.

- Units: J K-1. Valid range: no argument. Errors: none.
- Example (tested): `boltzmann() == value(Constant::BoltzmannConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `boltzmann_u()` keeps its uncertainty. See [`gas_constant`](#gas_constant) for energy per mole and temperature.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#boltzmann](../methods/named.md#boltzmann)

## `avogadro`

`pub const fn avogadro() -> f64`

The SI value of the avogadro constant, in mol-1. `avogadro_u()` gives a `Measured`.

- Units: mol-1. Valid range: no argument. Errors: none.
- Example (tested): `avogadro() == value(Constant::AvogadroConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `avogadro_u()` keeps its uncertainty. See [`atomic_mass_constant`](#atomic_mass_constant) for atomic mass scales.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#avogadro](../methods/named.md#avogadro)

## `gas_constant`

`pub const fn gas_constant() -> f64`

The SI value of the molar gas constant, in J mol-1 K-1. `gas_constant_u()` gives a `Measured`.

- Units: J mol-1 K-1. Valid range: no argument. Errors: none.
- Example (tested): `gas_constant() == value(Constant::MolarGasConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `gas_constant_u()` keeps its uncertainty. See [`boltzmann`](#boltzmann) for energy per particle and temperature.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#gas_constant](../methods/named.md#gas_constant)

## `gravitation`

`pub const fn gravitation() -> f64`

The SI value of the newtonian gravitation, in m3 kg-1 s-2. `gravitation_u()` gives a `Measured`.

- Units: m3 kg-1 s-2. Valid range: no argument. Errors: none.
- Example (tested): `gravitation() == value(Constant::NewtonianGravitation)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `gravitation_u()` keeps its uncertainty. See [`speed_of_light`](#speed_of_light) for calculations that also need the speed of light.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#gravitation](../methods/named.md#gravitation)

## `electron_mass`

`pub const fn electron_mass() -> f64`

The SI value of the electron mass, in kg. `electron_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `electron_mass() == value(Constant::ElectronMass)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `electron_mass_u()` keeps its uncertainty. See [`proton_mass`](#proton_mass) for comparisons of particle masses.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#electron_mass](../methods/named.md#electron_mass)

## `proton_mass`

`pub const fn proton_mass() -> f64`

The SI value of the proton mass, in kg. `proton_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `proton_mass() == value(Constant::ProtonMass)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `proton_mass_u()` keeps its uncertainty. See [`neutron_mass`](#neutron_mass) for comparisons of particle masses.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#proton_mass](../methods/named.md#proton_mass)

## `neutron_mass`

`pub const fn neutron_mass() -> f64`

The SI value of the neutron mass, in kg. `neutron_mass_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `neutron_mass() == value(Constant::NeutronMass)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `neutron_mass_u()` keeps its uncertainty. See [`proton_mass`](#proton_mass) for comparisons of particle masses.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#neutron_mass](../methods/named.md#neutron_mass)

## `atomic_mass_constant`

`pub const fn atomic_mass_constant() -> f64`

The SI value of the atomic mass constant, in kg. `atomic_mass_constant_u()` gives a `Measured`.

- Units: kg. Valid range: no argument. Errors: none.
- Example (tested): `atomic_mass_constant() == value(Constant::AtomicMassConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `atomic_mass_constant_u()` keeps its uncertainty. See [`avogadro`](#avogadro) for calculations that also count particles per mole.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#atomic_mass_constant](../methods/named.md#atomic_mass_constant)

## `fine_structure`

`pub const fn fine_structure() -> f64`

The SI value of the fine structure constant, in 1. `fine_structure_u()` gives a `Measured`.

- Units: 1. Valid range: no argument. Errors: none.
- Example (tested): `fine_structure() == value(Constant::FineStructureConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `fine_structure_u()` keeps its uncertainty. See [`elementary_charge`](#elementary_charge) for calculations that also need electric charge.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#fine_structure](../methods/named.md#fine_structure)

## `vacuum_permittivity`

`pub const fn vacuum_permittivity() -> f64`

The SI value of the epsilon 0, in F m-1. `vacuum_permittivity_u()` gives a `Measured`.

- Units: F m-1. Valid range: no argument. Errors: none.
- Example (tested): `vacuum_permittivity() == value(Constant::Epsilon0)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `vacuum_permittivity_u()` keeps its uncertainty. See [`vacuum_permeability`](#vacuum_permeability) for the magnetic constant of empty space.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#vacuum_permittivity](../methods/named.md#vacuum_permittivity)

## `vacuum_permeability`

`pub const fn vacuum_permeability() -> f64`

The SI value of the mu 0, in N A-2. `vacuum_permeability_u()` gives a `Measured`.

- Units: N A-2. Valid range: no argument. Errors: none.
- Example (tested): `vacuum_permeability() == value(Constant::Mu0)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `vacuum_permeability_u()` keeps its uncertainty. See [`vacuum_permittivity`](#vacuum_permittivity) for the electric constant of empty space.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#vacuum_permeability](../methods/named.md#vacuum_permeability)

## `stefan_boltzmann`

`pub const fn stefan_boltzmann() -> f64`

The SI value of the stefan boltzmann constant, in W m-2 K-4. `stefan_boltzmann_u()` gives a `Measured`.

- Units: W m-2 K-4. Valid range: no argument. Errors: none.
- Example (tested): `stefan_boltzmann() == value(Constant::StefanBoltzmannConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `stefan_boltzmann_u()` keeps its uncertainty. See [`boltzmann`](#boltzmann) for calculations that also need a temperature-to-energy scale.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#stefan_boltzmann](../methods/named.md#stefan_boltzmann)

## `rydberg`

`pub const fn rydberg() -> f64`

The SI value of the rydberg constant, in m-1. `rydberg_u()` gives a `Measured`.

- Units: m-1. Valid range: no argument. Errors: none.
- Example (tested): `rydberg() == value(Constant::RydbergConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `rydberg_u()` keeps its uncertainty. See [`bohr_radius`](#bohr_radius) for atomic length scales.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#rydberg](../methods/named.md#rydberg)

## `bohr_radius`

`pub const fn bohr_radius() -> f64`

The SI value of the bohr radius, in m. `bohr_radius_u()` gives a `Measured`.

- Units: m. Valid range: no argument. Errors: none.
- Example (tested): `bohr_radius() == value(Constant::BohrRadius)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `bohr_radius_u()` keeps its uncertainty. See [`rydberg`](#rydberg) for atomic spectral scales.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#bohr_radius](../methods/named.md#bohr_radius)

## `bohr_magneton`

`pub const fn bohr_magneton() -> f64`

The SI value of the bohr magneton, in J T-1. `bohr_magneton_u()` gives a `Measured`.

- Units: J T-1. Valid range: no argument. Errors: none.
- Example (tested): `bohr_magneton() == value(Constant::BohrMagneton)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `bohr_magneton_u()` keeps its uncertainty. See [`electron_mass`](#electron_mass) for calculations that also need the electron mass.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#bohr_magneton](../methods/named.md#bohr_magneton)

## `faraday`

`pub const fn faraday() -> f64`

The SI value of the faraday constant, in C mol-1. `faraday_u()` gives a `Measured`.

- Units: C mol-1. Valid range: no argument. Errors: none.
- Example (tested): `faraday() == value(Constant::FaradayConstant)`

**How it fits:** Use this named call instead of [`value`](#value) when the constant is known in advance; `faraday_u()` keeps its uncertainty. See [`elementary_charge`](#elementary_charge) for charge per particle.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [named.md#faraday](../methods/named.md#faraday)

## `find`

`pub fn find(text: &str) -> Result<Constant, LookupError<'_>>`

Exact key, then symbol, then name, without regard to case.

- Units: none. Valid range: any text. Errors: `LookupError` names the text.
- Example (tested): `find("c") == Ok(Constant::SpeedOfLight)`

**How it fits:** Pass the result to [`value`](#value) or [`measured`](#measured). Use [`from_key`](#from_key) for a case-sensitive key, or [`search`](#search) when only part of the text is known.
- Sources: defined by this library; method: [lookup.md#find](../methods/lookup.md#find)

## `from_key`

`pub fn from_key(key_text: &str) -> Result<Constant, LookupError<'_>>`

Exact key.

- Units: none. Valid range: any text. Errors: `LookupError` names the text.
- Example (tested): `from_key("planck") == Ok(Constant::Planck)`

**How it fits:** Use a key returned by [`key`](#key), then pass the result to [`value`](#value). Use [`find`](#find) instead for symbols or names.
- Sources: defined by this library; method: [lookup.md#from_key](../methods/lookup.md#from_key)

## `search`

`pub fn search(text: &str, out: &mut [Constant]) -> usize`

Writes matches into `out`; gives their number.

- Units: none. Valid range: any text and any `out` (an empty `out` gives 0). Errors: none; the number is at most `out.len()`.
- Example (tested): `search("neutron mass", &mut out) >= 1`

**How it fits:** Choose a returned constant and pass it to [`name`](#name) or [`value`](#value). This [linear search](https://en.wikipedia.org/wiki/Linear_search) writes into your buffer; use [`find`](#find) for a single exact match.
- Sources: defined by this library; method: [lookup.md#search](../methods/lookup.md#search)

## `list`

`pub fn list() -> impl Iterator<Item = Constant>`

All constants.

- Units: none. Valid range: no argument. Errors: none.
- Example (tested): `list().count() == 226`

**How it fits:** Visit each constant and call [`name`](#name), [`key`](#key) or [`value`](#value) for each entry. Use [`search`](#search) instead to restrict the results to matching text.
- Sources: defined by this library; method: [lookup.md#list](../methods/lookup.md#list)

## `codata_year`

`pub const fn codata_year() -> u16`

The CODATA year.

- Units: none (a year). Valid range: no argument. Errors: none.
- Example (tested): `codata_year() == 2022`

**How it fits:** Read this to identify the adjustment used by [`value`](#value) and [`measured`](#measured). Use [`years`](#years) to see the choices for [`value_in`](#value_in).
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

**How it fits:** Choose a year from [`years`](#years) before calling this function. Use [`measured_in`](#measured_in) to retain uncertainty, or [`value`](#value) for the default adjustment.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#value_in](../methods/years.md#value_in)

## `measured_in`

`pub fn measured_in(c: Constant, year: u16) -> Result<Measured<f64>, Error>`

The value and standard uncertainty of a constant in the adjustment of `year`.

- Units: see `unit`. Valid range: as `value_in`. Errors: as `value_in`.
- Example (tested): `measured_in(Constant::Planck, 2014)?.std_dev() == 8.1e-42`

**How it fits:** Use this instead of [`value_in`](#value_in) when a calculation needs uncertainty. Check [`is_exact_in`](#is_exact_in) for the same year, or use [`measured`](#measured) for the default adjustment.
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#measured_in](../methods/years.md#measured_in)

## `is_exact_in`

`pub fn is_exact_in(c: Constant, year: u16) -> Result<bool, Error>`

True when the constant is exact in that adjustment (the Planck constant is not exact in 2014 and exact in 2022).

- Units: none. Valid range: as `value_in`. Errors: as `value_in`.
- Example (tested): `is_exact_in(Constant::Planck, 2014) == Ok(false)`

**How it fits:** Use the same year as [`value_in`](#value_in) or [`measured_in`](#measured_in). An exact starting value cannot be used by [`change_in_sigma`](#change_in_sigma).
- Sources: CODATA Recommended Values of the Fundamental Physical Constants: 2010 (Table XLI); CODATA Recommended Values of the Fundamental Physical Constants: 2014 (Table II); CODATA Recommended Values of the Fundamental Physical Constants: 2022 (Table XXXIII); method: [years.md#is_exact_in](../methods/years.md#is_exact_in)

## `years`

`pub fn years() -> &'static [u16]`

The years of the adjustments that the library has.

- Units: none. Valid range: none. Errors: none.
- Example (tested): `years() == [2010, 2014, 2022]`

**How it fits:** Choose a returned year before calling [`value_in`](#value_in), [`measured_in`](#measured_in) or [`is_exact_in`](#is_exact_in). [`codata_year`](#codata_year) gives the default year instead.
- Sources: defined by this library; method: [years.md#years](../methods/years.md#years)

## `change_in_sigma`

`pub fn change_in_sigma(c: Constant, from_year: u16, to_year: u16) -> Result<f64, Error>`

(value in `to_year` - value in `from_year`) / uncertainty in `from_year`.

- Units: none (a count of standard uncertainties). Valid range: both years in `years()`; `c` in both; `c` not exact in `from_year`.
  Errors: `OutOfRange` names `from_year`, `to_year` or `c`; an exact `from_year` value names `from_year`.
- Example (tested): `change_in_sigma(Constant::Planck, 2010, 2014)` is finite

**How it fits:** Choose the years with [`years`](#years) and inspect the values with [`value_in`](#value_in). This [standard-score](https://en.wikipedia.org/wiki/Standard_score) comparison uses the starting uncertainty; check [`is_exact_in`](#is_exact_in) before using an exact starting value.
- Sources: defined by this library; method: [years.md#change_in_sigma](../methods/years.md#change_in_sigma)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
