I will inspect the Python generator and number-form metadata, then implement only the listed forms.
I will preserve the existing constant results and document why integer and ratio forms do not apply.
I will add coverage and focused tests, run the available lint commands, and leave the full gate to merge tests.
The metadata has 23 f32 forms and no ratio/integer forms; added a generator and typed exports using the C boundary.
The requested mw-test wrapper failed before running Rust tests because it passed pytest's --collect-only to cargo; focused native commands will verify the changes.
All five new Python tests pass, including every listed example, exact selector rejection, bool rejection and no NumPy import.
No table value exceeds f32 range; the oversized-value test checks argument rejection because these getters accept no real input. Next: existing fixtures, types and required lints.
The 16 Python tests, including Rust bit replay and oracle fixtures, pass; fixed the doctest entry point with absolute package imports.
Formatting, workspace clippy, Ruff, mypy, bibliography, page and language coverage checks pass. Adding focused C-error preservation checks before the final verification.
Final verification: all 17 Python tests pass (including bit-for-bit Rust replay), doctests pass, and the Rust generator freshness test passes.
All required lint commands pass with no findings; generated files, joined parts, bibliography, language coverage and user pages are current. The whole gate remains for merge tests, as required by this run.
Completed: generated Python f32 forms, documentation, coverage and edge cases; no integer or ratio forms were added because the metadata excludes them.
