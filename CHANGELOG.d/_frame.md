# Changelog

## Not released

<!-- parts -->

## 0.1.0

- The types and the CODATA 2022 table: `Constant`, `value`, `uncertainty`, `relative_uncertainty`, `unit`, `is_exact`, `measured`, `name`, `key`.
- Lookup and named constants: `find`, `from_key`, `search`, `list`, `codata_year`, `LookupError`, and 20 named functions with their `_u` forms.
- Earlier adjustments: `value_in`, `measured_in`, `is_exact_in`, `years`, `change_in_sigma` for CODATA 2010, 2014 and 2022. The 2018 adjustment is not in the library.
- The library has no standard library and no memory allocation (`no_std`). It builds for small processors, for example `thumbv7em-none-eabihf`.
- The development branch keeps `publish = false` in `Cargo.toml`; only the release copy on `main` removes it.
- User pages with examples for every function, and a guide on the value with its standard deviation and on exact constants.
- C library with one `rm_constants_` export for each public function, a header and a page. The shared library finds itself where it is installed.
- Packages over the same data: Python, npm (WebAssembly), Go, R, Perl, Java, C#, Ada, Fortran, COBOL, MATLAB and Octave, Excel add-in (Office.js), Excel XLL add-in.
- Pages for Kotlin, PHP, Swift and Visual Basic say that these packages are in preparation.
- The packages carry NOTICE with the licence text of the code that they contain.
