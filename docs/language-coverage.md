# Language coverage

Each language of this library gives you the functions of the C header, with the names of its own style.
A few functions are not in every language. This page lists each of them with the reason, so that you
can see what to use instead. A language that is not in the table has all the functions.

| language | function | reason |
|---|---|---|
| excel-xll | `*_u` | The name is UNCERTAINTY: one worksheet function gives the uncertainty of any constant, so there is no function for each constant. |
| excel-xll | `measured` | The name is VALUE and UNCERTAINTY: a worksheet function gives one cell, and the pair has two numbers. |
| excel-xll | `measured_in` | The name is VALUE_IN and UNCERTAINTY: a worksheet function gives one cell, and the pair has two numbers. |
| excel-xll | `list` | A worksheet function of this add-in gives one cell and cannot give an array of indexes; use FIND with a name. |
| excel-xll | `search` | A worksheet function of this add-in gives one cell and cannot give an array of matches; the name is FIND. |
| excel-xll | `years` | A worksheet function of this add-in gives one cell and cannot give an array of years; the name is CODATA_YEAR. |
