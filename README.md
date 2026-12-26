# ricemath-constants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-constants/blob/main/docs/pages/under-construction.md#vb)

The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. A program gets a constant by its name, by a key or by a search. The value can go into an uncertainty calculation without retyping.

## Use

Add the crate to `Cargo.toml` with the path of the source folder: `ricemath-constants = { path = "path/to/ricemath-constants" }`. The crate has no standard library and no memory allocation.
The library also runs on small processors without an operating system (tested build: ARM Cortex-M4F and M7, Rust target `thumbv7em-none-eabihf`).
It has the adjustments of 2010, 2014 and 2022. A constant is a variant of `Constant`.

- `value`, `uncertainty` and `unit` give the number, its standard uncertainty and its unit.
- `measured` gives the value with its standard uncertainty. The `Measured` type is shared by the ricemath libraries (`ricemath-core`), so the value goes into another ricemath library with no conversion.
- `find` and `search` get a constant by a key, a symbol or a name.
- `value_in` and `change_in_sigma` give the value of an older adjustment and its change.

## Example

```rust
use ricemath_constants::{measured, value, Constant};

let c = value(Constant::SpeedOfLight); // 299792458.0, exact
let alpha = measured(Constant::FineStructureConstant);
assert!(alpha.std_dev() > 0.0);
assert_eq!(c, 299_792_458.0);
```

## Numbers with an uncertainty

See docs/guide/numbers-with-an-uncertainty.md: the value with its standard deviation, and which constants are exact.

## Errors, uncertainty and the CODATA year

A function that can fail returns `Result<_, Error>`; read the `Err` value to see what was wrong, for example `value_in(Constant::Planck, 2018)` is an error because the library has no adjustment of 2018. `years()` lists the years that the library has. `uncertainty(c)` gives the standard uncertainty of a constant (0 for an exact constant), and `measured(c)` gives the value and its uncertainty together. The main table is CODATA 2022.

## C

The `capi/` folder builds a C library with one `rm_constants_` function for each function above. See docs/c-api.md.

## JavaScript

The `wasm/` folder builds the npm package `@ricemath/constants` (WebAssembly). See wasm/js/README.md.

## Excel

The `excel/` folder has the Excel functions `RICEMATH.CONSTANTS.*` (Office.js). See excel/README.md.

## Perl

The `perl/` folder holds the distribution `Math-RiceMath-Constants` over the C library. See perl/README.md.

## Ada

The `ada/` folder is the Alire crate `ricemath_constants` (`Long_Float`). See ada/README.md.

## MATLAB and Octave

The `matlab/` folder has the package `ricemath.constants` (a MEX file over the C library). See matlab/README.md.

Status: not released. Use the library from the source folder.

Licensed under MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.

<!-- bibliography:start -->
Sources: 58 of 58 public functions name a source and a method that were checked. See [the bibliography](docs/pages/bibliography.md).
<!-- bibliography:end -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
