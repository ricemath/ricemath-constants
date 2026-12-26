# Numbers with an uncertainty

Most constants are measured. A measured number has a value and a standard deviation (`std_dev`). This library gives both.

## A plain call

```rust
use ricemath_constants::{value, Constant};

let alpha = value(Constant::FineStructureConstant);
println!("{alpha:e}");
```

```text
7.2973525643e-3
```

The plain call gives the value and nothing else.

## Without uncertainty nothing changes

The plain calls (`value`, `uncertainty`, `unit`) work as before. A program that never asks for a standard deviation does not need to change. The uncertain call is a second function, not a new mode.

## When to use it

Use the uncertain call when your result must say how well it is known. Use the plain call when you only need the number.

## What `std_dev` means

`std_dev` is the standard uncertainty: one standard deviation of the measured value. It is never negative. A `std_dev` of 0 marks an exact number. `Measured::exact(x)` makes such a number, and `Measured::new(x, s)` makes a measured one. The `Measured` type is shared by the ricemath libraries (`ricemath-core`). `Measured::new` refuses a negative, infinite or NaN `s`.

## Example: plain and uncertain side by side

```rust
use ricemath_constants::{measured, value, Constant};

for c in [Constant::FineStructureConstant, Constant::SpeedOfLight] {
    let m = measured(c);
    println!("plain: {:e}", value(c));
    println!("uncertain: {:e} +/- {:e}", m.value(), m.std_dev());
}
```

```text
plain: 7.2973525643e-3
uncertain: 7.2973525643e-3 +/- 1.1e-12
plain: 2.99792458e8
uncertain: 2.99792458e8 +/- 0e0
```

The speed of light is exact: its `std_dev` is 0.

The same call in other languages:

| Language | Plain | Uncertain |
| --- | --- | --- |
| Rust | `value(c)` | `measured(c)` |
| C | `rm_constants_value` | `rm_constants_measured` (value and `std_dev`) |
| Python | `rm.value("fine_structure")` | `rm.measured("fine_structure")`, or `rm.fine_structure_u()` |
| Go | `constants.Value(c)` | `constants.Measured(c)`, or `constants.FineStructureU()` |
| C# | `Codata.Value(c)` | `Codata.Measured(c)` |
| Ada | `Value (C)` | `Measured (C)` |
| COBOL | `rm_constants_value` | `rm_constants_measured` |
| Excel | `RICEMATH.CONSTANTS.VALUE` | `RICEMATH.CONSTANTS.MEASURED` |

See the README.md of each language folder for the exact spelling.

## Which constants are exact

`is_exact(c)` tells it. In the 2022 adjustment the exact constants are the speed of light, the Planck constant, the elementary charge, the Boltzmann constant and the Avogadro constant. The others are measured, for example the fine-structure constant and the electron mass. `is_exact_in(c, year)` answers for an older adjustment.

```rust
use ricemath_constants::{is_exact, Constant};

println!("{}", is_exact(Constant::SpeedOfLight));
println!("{}", is_exact(Constant::FineStructureConstant));
```

```text
true
false
```

## A warning and an unavailable output

A function with an uncertain input gives an `Uncertain` result: a value, a `std_dev` and maybe a warning. A warning names the input. An output that cannot be given is `Unavailable`, with a reason.

```rust
use ricemath_constants::{Unavailable, Uncertain, Warning, WarningKind};

let r = Uncertain {
    value: 1.5,
    std_dev: 0.25,
    warning: Some(Warning { kind: WarningKind::NearLimit, input: "x" }),
};
println!("{r}");
println!("{}", Unavailable { reason: "slope is zero" });
```

```text
1.5 +/- 0.25 (warning: near_limit: x)
unavailable: slope is zero
```

## Linked inputs

When two inputs are linked, you give a correlation matrix. It must be symmetric, have 1 on the diagonal and be positive semidefinite. A matrix that is not valid is an error:

```rust
use ricemath_constants::UncertainError;

println!("{}", UncertainError::BadCorrelation { reason: "is not symmetric" });
```

```text
correlation matrix is not symmetric
```

## The method is first order

A result's `std_dev` comes from a first-order (linear) step: the slope of the function at the inputs times their `std_dev`. For a large `std_dev`, or a sharply curved function, the real spread can differ. A warning shows when the value plus or minus 2 standard deviations leaves the valid range of an input.

## What "exact" means here

A fraction in a formula stays two integers until one rounding to a 64-bit number (see spec/exact.md). The result itself is a rounded number with a standard deviation of 0. It is the 64-bit number nearest to the exact value.
