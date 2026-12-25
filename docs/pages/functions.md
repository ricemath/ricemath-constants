# Functions

Each function takes a `Constant`. No input makes a function panic. Doc tests run the examples.

## `value`

`pub fn value(c: Constant) -> f64`

The recommended value of a constant, in the unit of `unit`.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `value(Constant::SpeedOfLight) == 299792458.0`

## `uncertainty`

`pub fn uncertainty(c: Constant) -> f64`

The standard uncertainty, in the unit of `unit`; 0 when exact.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `uncertainty(Constant::Planck) == 0.0`

## `relative_uncertainty`

`pub fn relative_uncertainty(c: Constant) -> f64`

uncertainty / |value|, no unit; 0 when exact.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `relative_uncertainty(Constant::FineStructureConstant) is about 1.6e-10`

## `unit`

`pub fn unit(c: Constant) -> &'static str`

The unit as the document prints it in ASCII; `1` when the number has no unit.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `unit(Constant::SpeedOfLight) == "m s-1"`

## `is_exact`

`pub fn is_exact(c: Constant) -> bool`

True when the constant has no uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `is_exact(Constant::BoltzmannConstant) is true`

## `measured`

`pub fn measured(c: Constant) -> Measured<f64>`

The value with its standard uncertainty, for a calculation with uncertainty.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `measured(Constant::ElectronMass).std_dev() > 0.0`

## `name`

`pub fn name(c: Constant) -> &'static str`

The name in plain words.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `name(Constant::SpeedOfLight) == "speed of light in vacuum"`

## `key`

`pub fn key(c: Constant) -> &'static str`

The key in snake case, as in spec/constants.tsv.

- Units: see `unit`. Valid range: any `Constant`. Errors: none.
- Example (tested): `key(Constant::SpeedOfLight) == "speed_of_light"`

## Types

`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`, `UncertainError`, `Propagated`, `Budget` follow spec/uncertainty.md. `Measured::new` returns `BadStdDev` for a negative, infinite or NaN standard deviation.
