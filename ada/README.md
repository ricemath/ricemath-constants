# ricemath_constants (Ada)

The Ada library of the CODATA constants. Each value is a `Long_Float`. A call with a bad input
raises `Constants_Error`; its message starts with the kind and then the argument name.

## Functions that the library does not have

The coverage test reads this list. A line that starts with `- absent:` names a public Rust
function and the reason.

- absent: `new` — the type `Uncertain` of the Rust crate is not in the Ada library; the record `Measured_Number` holds a value and a deviation instead.

## Tests

`tools/ada_gate.sh` builds the library with all warnings as errors, runs `ada/tests` and replays
the fixtures of `tests/data` against the Rust results.
