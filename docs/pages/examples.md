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
