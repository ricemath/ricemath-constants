# ricemath-constants plan

## Purpose

The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. A program gets a constant by its name, by a key or by a search. The value can go into an uncertainty calculation without retyping.

Why a new library: units-glue converts units and dimensional holds dimensionless numbers; no ricemath library gives a constant as a value with its uncertainty.

## The rules of the design

- `f64`, `no_std`, no memory allocation, no unsafe code. The only dependency is `libm`.
- Each number is measured (a value and a standard deviation) or exact. Each function has a plain call for a novice;
  the calls for uncertainty follow `spec/uncertainty.md`. An exact number stays exact (`spec/exact.md`).
- A number that a source measured or chose is data with its citation, never a literal in a function.
- Units: an argument with no unit in its name is SI or has no dimension. Each other unit is in the name.
- An error names the argument and the rule. No input makes a function panic.

## Tasks (a chain, in this order)

| Task | Work |
|---|---|
| `CONSTANTS-CODATA-2022-TABLE-AND-TYPES-RS` | the types and the table of the CODATA 2022 constants (done; rows not read with certainty are in docs/expansion/codata-2022.md) |
| `CONSTANTS-LOOKUP-SEARCH-AND-NAMED-GETTERS-RS` | search, list and named functions for the common constants (done) |
| `CONSTANTS-EARLIER-ADJUSTMENTS-2014-AND-2010-RS` | the values of the CODATA 2014 and 2010 adjustments (done; the 2018 adjustment is not in the library) |
| `CONSTANTS-EXCEL-OFFICE-JS-FUNCTIONS-AND-PAGE` | the Excel functions in excel/ over the npm package (done)|

The Excel XLL add-in (`excel-xll/`) registers one worksheet function `RM.CONSTANTS.<NAME>` for each C function with number or text arguments.

After the chain: the C library, the npm package and the Python package, then the other languages, each in its own
folder of this repository, the user pages and the release files.

The Ada library is in `ada/` with its user page `ada/README.md`; `tests/ada_page.rs` compiles and runs the example of the page.

## Not in this library

Unit conversion (ricemath-units-glue). Astronomical constants (ricemath-astro-obs). Atomic weights of the elements.

