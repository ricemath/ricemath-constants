# Compare a constant across CODATA adjustments

Call `value_in(c, year)` for the value in an adjustment. Call `change_in_sigma(c, from_year, to_year)` for the change, counted in standard uncertainties of the earlier year.

## Example

```rust
use ricemath_constants::{change_in_sigma, value_in, years, Constant};

println!("{:?}", years());
println!("{:?}", value_in(Constant::Planck, 2014));
println!("{:?}", value_in(Constant::Planck, 2022));
println!("{:?}", change_in_sigma(Constant::NewtonianGravitation, 2014, 2022));
```

```text
[2010, 2014, 2022]
Ok(6.62607004e-34)
Ok(6.62607015e-34)
Ok(0.7096774193517543)
```

## The same call in Python

```python
import pyrmathconstants as rm

print(rm.years())  # [2010, 2014, 2022]
print(rm.value_in("planck", 2014))  # 6.62607004e-34
print(rm.change_in_sigma("newtonian_gravitation", 2014, 2022))
```

## Inputs

| Name | Unit | Range | Outside the range |
| --- | --- | --- | --- |
| `c` | none | a constant that both adjustments have | `Error::OutOfRange` |
| `year`, `from_year`, `to_year` | calendar year | one of `years()` | `Error::OutOfRange` |

The result of `value_in` has the unit of the constant. The result of `change_in_sigma` has no unit.

## Errors

Each function returns `Error::OutOfRange` and names the input. Check the year against `years()`. `change_in_sigma` also fails when the constant is exact in `from_year`: there is no uncertainty to divide by.

```rust
use ricemath_constants::{change_in_sigma, value_in, Constant};

println!("{}", value_in(Constant::Planck, 2018).unwrap_err());
println!("{}", change_in_sigma(Constant::Planck, 2022, 2014).unwrap_err());
```

```text
`year` is out of range: the library has no adjustment of this year, see `years()`
`from_year` is out of range: the constant is exact in that year, so it has no uncertainty to divide by
```

## Pitfalls

- Put the earlier year first in `change_in_sigma`. The earlier uncertainty is the divisor.
- Some constants of 2022 are not in older adjustments.

## Related

[`value_in`, `change_in_sigma` and `years`](../pages/functions.md), [check if a constant is exact](check-if-a-constant-is-exact.md).
