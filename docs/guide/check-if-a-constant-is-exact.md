# Check if a constant is exact

Call `is_exact(c)`. It gives `true` when the constant has no uncertainty in the 2022 adjustment. Call `is_exact_in(c, year)` for an older adjustment.

## Example

```rust
use ricemath_constants::{is_exact, is_exact_in, Constant};

println!("{}", is_exact(Constant::Planck));
println!("{}", is_exact(Constant::ProtonMass));
println!("{:?}", is_exact_in(Constant::Planck, 2014));
```

```text
true
false
Ok(false)
```

## The same call in Python

```python
import pyrmathconstants as rm

print(rm.is_exact("planck"))  # True
print(rm.is_exact_in("planck", 2014))  # False
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `c` | none | any variant of `Constant` | The type does not allow another value. |
| `year` | calendar year | one of `years()` | `is_exact_in` returns `Error::OutOfRange`. |

## Errors

`is_exact` has no error. `is_exact_in` returns `Error::OutOfRange` for a year that the library does not have. Call `years()` to list the years that it has.

## Pitfalls

- A constant can be exact in one adjustment and measured in another. The Planck constant is exact in 2022 and not exact in 2014.
- `is_exact_in(c, 2018)` is an error: no adjustment of 2018 is in the library.

## Related

[`is_exact` and `is_exact_in`](../pages/functions.md), [numbers with an uncertainty](numbers-with-an-uncertainty.md).
