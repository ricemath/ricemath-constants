# Methods: lookup

The rules of lookup are defined by this library. They use the table of `spec/aliases.tsv` (columns: alias, key, kind) and the keys and names of the table. All text comparison is on ASCII case only (`eq_ignore_ascii_case`).

## find

What it calculates: the constant that a text names. Steps, in this order, with the first success returned: (1) a key that equals the text; (2) an alias of kind `symbol` that equals the text; (3) a name that equals the text; (4) an alias of kind `name` that equals the text. In steps 2 and 4 the alias table is scanned line by line; when two different keys share the alias, the result is an error. Valid range: any text. Errors: `LookupError::NotFound` with the text; `LookupError::Ambiguous` with the text and both keys. No input makes it panic. Derivation: none; this is a definition of this library.

## from_key

What it calculates: the constant with an exact key (case-sensitive). Steps: a linear scan of all constants, comparing `key(c)` to the text with `==`. Errors: `LookupError::NotFound` with the text. Valid range: any text.

## search

What it calculates: the constants whose key, name or an alias contains the text, without regard to case. Steps: it scans all constants in table order; for each it tests key, name and then each alias by a byte-window comparison (an empty text matches every constant). It writes matches to `out` and stops when `out` is full. It returns the number written. Valid range: any text, any slice, also empty. Errors: none.

## list

What it calculates: all constants in table order. Steps: it returns an iterator over `Constant::ALL`. Valid range: none. Errors: none.

## codata_year

What it calculates: the year of the adjustment of the table, 2022. The table comes from CODATA 2022 (Mohr, Newell, Taylor, Tiesinga), read directly. Steps: a `const` function that returns the number 2022. Valid range: none. Errors: none.
