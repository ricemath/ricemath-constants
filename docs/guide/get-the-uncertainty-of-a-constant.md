# Get the uncertainty of a constant

Call `uncertainty(c)` for the standard uncertainty, in the unit of the constant. Call `relative_uncertainty(c)` for the same number divided by the absolute value. Call `measured(c)` for the value and the uncertainty together.

## Example

```rust
use ricemath_constants::{measured, relative_uncertainty, uncertainty, Constant};

let c = Constant::ProtonMass;
println!("{:e}", uncertainty(c));
println!("{:e}", relative_uncertainty(c));
let m = measured(c);
println!("{:e} +/- {:e}", m.value(), m.std_dev());
```

```text
5.2e-37
3.1088914472088803e-10
1.67262192595e-27 +/- 5.2e-37
```

## The same call in Python

```python
import pyrmathconstants as rm

print(rm.uncertainty("proton_mass"))  # 5.2e-37
print(rm.measured("proton_mass"))  # Measured(value=1.67262192595e-27, std_dev=5.2e-37)
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `c` | none | any variant of `Constant` | The type does not allow another value. |

`uncertainty` has the unit of the constant. `relative_uncertainty` has no unit.

## Errors

These functions have no error and never panic.

## Pitfalls

- An uncertainty of 0 means the constant is exact. It does not mean a missing value. See [check if a constant is exact](check-if-a-constant-is-exact.md).
- The uncertainty is one standard deviation, not a limit.
- `relative_uncertainty` is 0 for an exact constant.

## Related

[`uncertainty`, `relative_uncertainty` and `measured`](../pages/functions.md), [numbers with an uncertainty](numbers-with-an-uncertainty.md).
