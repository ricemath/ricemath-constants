# Methods: earlier adjustments

The library holds the adjustments of 2010 (CODATA 2010, Table XLI of the document), 2014 (CODATA 2014, Table II) and 2022 (Table XXXIII). The tables are made from `spec/constants_2010.tsv`, `spec/constants_2014.tsv` and `spec/constants.tsv`. The adjustment of 2018 is not in the library. The tables of 2010 and 2014 do not have every constant of 2022.

## years

What it calculates: the years of the adjustments that the library holds. Steps: it returns the fixed slice `[2010, 2014, 2022]`. Valid range: none. Errors: none.

## value_in

What it calculates: the value of a constant in the adjustment of one year. Steps: for 2022 it reads the row `TABLE[c]`; for 2010 and 2014 it searches the table of that year for a row with the key of the constant and returns its value; any other year is an error. Valid range: a year of `years()`; a constant that the adjustment has. Errors: `Error::OutOfRange` naming `year`, or naming `c` when the adjustment has no such constant.

## measured_in

What it calculates: the constant as a `Measured` number in one year. Steps: it finds the row as for `value_in`; when the uncertainty is above 0 it returns `Measured::new(value, uncertainty)`, otherwise `Measured::exact(value)`. Valid range and errors: as for `value_in`.

## is_exact_in

What it calculates: whether the constant is exact in one year. Steps: it finds the row as for `value_in` and tests that the uncertainty is 0. Valid range and errors: as for `value_in`.

## change_in_sigma

What it calculates: the change of a constant between two adjustments, in units of the standard uncertainty of the earlier one; no unit.

Equation: `s = (x_to - x_from) / u_from`, where `x` is the value in the named year and `u_from` is the standard uncertainty in `from_year`, both in the unit of the constant.

Derivation: this is the definition of a difference in units of a standard uncertainty. Steps: it finds both rows as for `value_in` (`from_year` first); when `u_from > 0` it returns the quotient, otherwise it returns an error. Valid range: both years in `years()`; the constant in both; not exact in `from_year`. Errors: `Error::OutOfRange` naming `from_year`, `to_year` or `c`; it names `from_year` also when the constant is exact there, because the division has no meaning.
