# Examples

Three worked examples. The tests in `tests/examples_pages.rs` run the code of each example and
compare the output with the text block on this page.

## 1. A value with its standard uncertainty

```rust
use ricemath_constants::{is_exact, measured, unit, Constant};

let alpha = measured(Constant::FineStructureConstant);
println!("value: {:e}", alpha.value());
println!("standard uncertainty: {:e}", alpha.std_dev());
println!("unit: {}", unit(Constant::FineStructureConstant));
println!("exact: {}", is_exact(Constant::FineStructureConstant));
```

Output:

```text
value: 7.2973525643e-3
standard uncertainty: 1.1e-12
unit: 1
exact: false
```

## 2. Find a constant by a short name, and see when it became exact

```rust
use ricemath_constants::{find, is_exact_in, key, name};

let c = find("h").unwrap();
println!("key: {}", key(c));
println!("name: {}", name(c));
println!("exact in 2014: {:?}", is_exact_in(c, 2014));
println!("exact in 2022: {:?}", is_exact_in(c, 2022));
println!("no such constant: {:?}", find("no such constant").is_err());
```

Output:

```text
key: planck
name: Planck constant
exact in 2014: Ok(false)
exact in 2022: Ok(true)
no such constant: true
```

## 3. One constant in the three adjustments

```rust
use ricemath_constants::{change_in_sigma, value_in, years, Constant};

let c = Constant::ProtonMass;
for year in years() {
    println!("{year}: {:e}", value_in(c, *year).unwrap());
}
let shift = change_in_sigma(c, 2014, 2022).unwrap();
println!("shift 2014 to 2022 in standard uncertainties: {shift:.3}");
println!("year 2018: {}", value_in(c, 2018).unwrap_err());
```

Output:

```text
2010: 1.672621777e-27
2014: 1.672621898e-27
2022: 1.67262192595e-27
shift 2014 to 2022 in standard uncertainties: 1.331
year 2018: `year` is out of range: the library has no adjustment of this year, see `years()`
```
