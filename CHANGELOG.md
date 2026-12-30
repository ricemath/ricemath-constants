# Changelog

- The wheels workflow publishes pyrmathconstants to PyPI from a tag py-v<version> (trusted publishing, environment pypi), after the wheels are built and tested; the version of each wheel must match the tag.

- The GitHub check runs in the shared tool image.

- The gate and the platform workflow (native, Alpine and emulated jobs) test the unpacked crate package; the include list of Cargo.toml leaves out the tests of the repository (documents, lint, generators, Ada, workflows), which still run in tools/gate.sh.

- The crate package includes spec/aliases.tsv, which src/lookup.rs reads with `include_str!`, so the unpacked package builds; tests/package_includes.rs fails when an `include_str!` or `include_bytes!` file of src/ is missing from the include list of Cargo.toml.

- The R page gives the full install: clone, build the C library with `cargo build --release`, then `R CMD INSTALL r`, with the tools each step needs. A new test in r/tests/testthat/ runs the R examples of r/README.md in order and fails when one stops.
- Pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation; the language line links them, and tools/gate.sh runs the `gate.sh` of each folder when it exists.

- The shared C library names itself as `libricemath_constants_capi.so` (Linux) and `@rpath/libricemath_constants_capi.dylib` (macOS), so a program finds it where it is installed, not in the build folder; the release check tests this and runs the library from a new folder.

- The NOTICE file has the licence text of each crate that a compiled package contains (now libm, MIT only), written by `tools/third_party_notices.py`; the gate checks it with `--check`. The wheel, the npm package and the Go package carry NOTICE with the licence files.

- The user pages have a language line, a footer with the mark `<!-- user-page -->` and release notes; README.md has Install, Quick start, Functions and Release notes; docs/pages/under-construction.md lists the languages with no package yet; tools/check_pages.py checks the pages in the gate.

- The crate has lint standard v1: shared lint tables in the workspace, `tools/lint/check_lints.py`, a baseline of the `expect` exceptions, a ruff baseline for Python, and a gate step for them. No result changes.

- Rust API change, for release 0.2.0: `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`num_core::measured`), so a measured value can go into another ricemath library. `Fraction` is exported, and `Measured::new` returns the shared error, which `UncertainError` accepts with `From`. No result changes.

- The Python type check (`mypy --strict`) is green, and the gate fails with a message that names mypy when mypy is missing instead of skipping the step.

- The user pages of the 14 languages and docs/pages/functions.md have the line `<!-- user-page -->`, install from the source folder, and are checked by tests/user_pages.rs.

- The GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests; a task branch is gated on the computer before the merge, so it no longer starts a GitHub run.

## 0.1.0

- The repository no longer commits `excel/node_modules`, a link to a folder of one computer. The gate links the JS tools folder for its Excel step and removes the link after it.

- The gate builds the library for `thumbv7em-none-eabihf` (without the standard library) and runs its tests as `aarch64-unknown-linux-gnu` code under `qemu-aarch64`. README.md names the built target.

- A guide page, docs/guide/numbers-with-an-uncertainty.md, on the value with its standard deviation and on exact constants.

- The types and the CODATA 2022 table: `Constant`, `value`, `uncertainty`, `relative_uncertainty`, `unit`, `is_exact`, `measured`, `name`, `key`.

- Lookup and named constants: `find`, `from_key`, `search`, `list`, `codata_year`, `LookupError`, `spec/aliases.tsv`, and 20 named functions with their `_u` forms.

- Earlier adjustments: `value_in`, `measured_in`, `is_exact_in`, `years`, `change_in_sigma` for CODATA 2010, 2014 and 2022; `spec/constants_2014.tsv`, `spec/constants_2010.tsv`. The 2018 adjustment is not in the library.

- User pages: `docs/pages/functions.md` and `docs/pages/examples.md`; `docs/validation-report.json` (made by `tools/validation_report.py`).
- C library: the workspace member `capi/` (`ricemath-constants-capi`) with one `rm_constants_` export for each public function, the header `capi/include/ricemath_constants.h` and `docs/c-api.md`.

- npm package: the workspace member `wasm/` (`ricemath-constants-wasm`) builds for `wasm32-unknown-unknown`; `wasm/js/` has the ES module `@ricemath/constants`, its types and its user page.

- Python package: `python/` holds `pyrmathconstants` (ctypes over the C library, type hints, `ConstantsError`), its tests and its user page.

- Ada gate step: `tools/ada_gate.sh` builds `ada/` with warnings as errors, runs its tests and replays `tests/data` against the Rust results.
- Ada library: `ada/` has the Alire crate `ricemath_constants` (Ada 2022, `Long_Float`, one exception `Constants_Error`); its tables are written by `tools/gen_ada.py`.
- Ada user page: `ada/README.md` has the install steps, one example that `tests/ada_page.rs` compiles and runs, how to read an error, every function and the release notes.
- Go package in go/ (pure Go, errors.Is and errors.As) with its user page go/README.md; tools/gen_go.py writes its tables.
- Excel add-in in excel/: custom functions in the namespace RICEMATH.CONSTANTS over wasm/js; tools/gen_excel.py writes its functions.json, manifest.xml, registry and page.
- Perl distribution in perl/ (FFI::Platypus over the C library, an exception class with kind, name and reason); tools/gen_perl.py writes its named functions and user page.
- Excel XLL add-in: `excel-xll/` (`ricemath-constants-xll`, a cdylib) registers `RM.CONSTANTS.<NAME>` worksheet functions with argument help; an error gives `#VALUE!` or `#NUM!`; its user page is `excel-xll/README.md`.
- MATLAB and Octave package in matlab/ (MEX gateway over the C library, `ricemath.constants` namespace); tools/gen_matlab.py writes the gateway and the .m files.
