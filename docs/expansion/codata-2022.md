# CODATA 2022: what is not in spec/constants.tsv

The table is Table XXXIII of the document (the full list of recommended values). It is read by `tools/extract_codata.py`;
each row is read two times: the digits, and then the relative uncertainty of the document must agree with the
uncertainty divided by the value.

Not in the table (a later task may add them, each from the same document):

- The rows of Tables XXXIV to XXXVII (x-ray quantities, non-SI units, energy equivalents). They are products of
  constants already in the table.
- The molar mass of carbon-12 (the relative uncertainty is on the next line of the text, so the row is not read with
  certainty), the molar volumes of an ideal gas, the Loschmidt constants and the Sackur-Tetrode constants (the
  rows have two conditions each and the layout of the text is not safe to read).
- Two of the seven defining constants of the SI (the caesium frequency and the luminous efficacy) are not rows of
  Table XXXIII, so they are not in the table.

The exact values that the document prints with three dots (`form` is `truncated`) are computed by
`tools/gen_table.py` from the defining integers; the generator stops when the digits of the document are not the
leading digits of the computed value. The digits in the tsv file are the digits of the document.
The functions of later tasks (search, named getters, earlier adjustments) are in PLAN.md.

The 2014 and 2010 tables (`spec/constants_2014.tsv`, `spec/constants_2010.tsv`) have 162 rows each, all with a key of the
2022 table. The rows of the 2022 table that the older adjustments do not have give `Error::OutOfRange` that names `c`.
