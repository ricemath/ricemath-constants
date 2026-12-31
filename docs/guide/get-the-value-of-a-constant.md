# Get the value of a constant

Call `value(c)` to get the number and `unit(c)` to get its unit. The number is an `f64` in the unit that `unit(c)` names.

## Example

```rust
use ricemath_constants::{unit, value, Constant};

let m = value(Constant::ElectronMass);
println!("{m:e} {}", unit(Constant::ElectronMass));
```

```text
9.1093837139e-31 kg
```

## The same call in Python

```python
import pyrmathconstants as rm

print(rm.value("electron_mass"), rm.unit("electron_mass"))  # 9.1093837139e-31 kg
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `c` | none | any variant of `Constant` | The type does not allow another value. |

The result has the unit of `unit(c)`. A number with no unit has the unit `1`.

## Errors

`value` and `unit` have no error and never panic. To get a constant from text, see [find a constant by name](find-a-constant-by-name.md).

## Pitfalls

- Read the unit with `unit(c)`. The units are not all SI base units: the Planck constant is in J Hz-1 and the gravitation constant is in m3 kg-1 s-2.
- The library uses `f64` only. Do not store the value in an `f32`: the cast drops digits.
- The value is a CODATA 2022 number. For an older adjustment see [compare a constant across adjustments](compare-a-constant-across-adjustments.md).
- A measured constant has an uncertainty. Use `measured(c)` when your result must say how well it is known. See [numbers with an uncertainty](numbers-with-an-uncertainty.md).

## Related

[`value`, `unit` and the other functions](../pages/functions.md), [get the uncertainty of a constant](get-the-uncertainty-of-a-constant.md).
