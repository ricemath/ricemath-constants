# ricemath-constants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)







The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. A program gets a constant by its name, by a key or by a search. The value can go into an uncertainty calculation without retyping.

## Install

There is no release yet. Use the crate from its source folder. Add this line to `Cargo.toml`:

```toml
ricemath-constants = { path = "path/to/ricemath-constants" }
```

After the first release, `cargo add ricemath-constants` will add it. The crate has no standard library and no memory allocation. It also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).

## Quick start

```rust
use ricemath_constants::{measured, value, Constant};

fn main() {
    let c = value(Constant::SpeedOfLight);
    let alpha = measured(Constant::FineStructureConstant);
    println!("c = {c}");
    println!("alpha is positive: {}", alpha.value() > 0.0);
}
```

This prints:

```text
c = 299792458
alpha is positive: true
```

The library has the adjustments of 2010, 2014 and 2022. A constant is a variant of `Constant`.

- `value`, `uncertainty` and `unit` give the number, its standard uncertainty and its unit.
- `measured` gives the value with its standard uncertainty. The `Measured` type is shared by the ricemath libraries (`ricemath-core`), so the value goes into another ricemath library with no conversion.
- `find` and `search` get a constant by a key, a symbol or a name.
- `value_in` and `change_in_sigma` give the value of an older adjustment and its change.

A function that can fail returns `Result<_, Error>`; read the `Err` value to see what was wrong. For example `value_in(Constant::Planck, 2018)` is an error because the library has no adjustment of 2018. `years()` lists the years that the library has. `uncertainty(c)` gives the standard uncertainty of a constant (0 for an exact constant). The main table is CODATA 2022.

See docs/guide/numbers-with-an-uncertainty.md for the value with its standard deviation and for the exact constants.

See [the guides](docs/guide/index.md) for the common tasks: get a value, find a constant, get an uncertainty, check if a constant is exact, and compare adjustments.

## Functions

Each function has its unit, its range, its errors and its sources on [the page of the functions](docs/pages/functions.md). The other languages are in the line at the top of this page.

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds the result one time, and `name_u` gives a measured value with its standard deviation. The form `name_ratio` takes integers and exact ratios, and its result is exact only when the function has a formula of `+`, `-`, `*` and `/`. An integer of 64 bits that `f64` cannot hold is an error. The file `docs/number-forms.tsv` has the list of the forms of each function. The page of the functions has one example of each form.

The [bibliography](https://github.com/ricemath/ricemath-constants/blob/main/docs/bibliography/README.md) names the source of each function.

## Release notes

- The Rust types `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are the shared types of `ricemath-core`, so a measured value can go into another ricemath library. `Fraction` is exported, and `Measured::new` returns the shared error. This is for release 0.2.0.
- Release 0.1.0: the CODATA 2022 table, with `value`, `uncertainty`, `unit`, `is_exact`, `measured`, `name` and `key`; `find`, `search` and 20 named constants; the adjustments of 2010 and 2014 with `value_in` and `change_in_sigma`; a guide page; a C library; an npm package.

See CHANGELOG.md for the full list.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
