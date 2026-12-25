# ricemath-constants

The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. A program gets a constant by its name, by a key or by a search. The value can go into an uncertainty calculation without retyping.

## Example

```rust
use ricemath_constants::{measured, value, Constant};

let c = value(Constant::SpeedOfLight); // 299792458.0, exact
let alpha = measured(Constant::FineStructureConstant);
assert!(alpha.std_dev() > 0.0);
assert_eq!(c, 299_792_458.0);
```

## C

The `capi/` folder builds a C library with one `rm_constants_` function for each function above. See docs/c-api.md.

## JavaScript

The `wasm/` folder builds the npm package `@ricemath/constants` (WebAssembly). See wasm/js/README.md.

Status: not released. The functions are being written.

Licensed under MIT OR Apache-2.0, at your option; see LICENSE-MIT and LICENSE-APACHE.
Copyright (c) 2026 Kevin J. Rice.
