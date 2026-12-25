# Methods: the table functions

These functions read one row of the table of the 2022 adjustment (`src/table_2022.rs`, made by `tools/gen_table.py` from `spec/constants.tsv`). A `Constant` variant is its own index in the table. Source of the numbers: CODATA 2022 Table XXXIII, read directly.

## value

What it calculates: the recommended value of a constant, in the unit of `unit`. Steps: it returns the `value` field of the row `TABLE[c as usize]`. No branch, no series, no iteration. Valid range: any constant. Errors: none.

## uncertainty

What it calculates: the standard uncertainty, in the unit of `unit`. Steps: it returns the `uncertainty` field of the row. The field is 0 for an exact constant. Valid range: any constant. Errors: none.

## relative_uncertainty

What it calculates: the relative standard uncertainty, a number with no unit.

Equation: `u_r = u / |x|`, where `x` is the value and `u` is the standard uncertainty, both in the unit of the constant.

Derivation: this is the definition of the relative standard uncertainty, from the two stored fields. Steps: when `|x| > 0` the function divides `u` by `|x|`; otherwise it returns 0 (no division by zero). An exact constant has `u = 0`, so the result is 0. Valid range: any constant. Errors: none.

## unit

What it calculates: the unit text of the constant as the document prints it, in ASCII (`J Hz-1`); `1` when the number has no unit. Steps: it returns the `unit` field of the row. Valid range: any constant. Errors: none.

## is_exact

What it calculates: whether the constant has no uncertainty. Steps: it returns the `exact` field of the row, which the table generator sets from the document. Valid range: any constant. Errors: none.

## measured

What it calculates: the constant as a `Measured` number (value and standard deviation). Steps: when the row is exact it returns `Measured::exact(value)`. Otherwise it returns `Measured::new(value, uncertainty)`; the uncertainty of an inexact row is finite and positive, so `new` does not refuse it, and the fallback `Measured::exact(value)` is not reached. Valid range: any constant. Errors: none.

## name

What it calculates: the name of a constant in plain words. Steps: it returns the `name` field of the row. Valid range: any constant. Errors: none.

## key

What it calculates: the key of a constant, its name in snake case, as in `spec/constants.tsv`. The key is an identifier of this library; no published work defines it. Steps: it returns the `key` field of the row. Valid range: any constant. Errors: none.
