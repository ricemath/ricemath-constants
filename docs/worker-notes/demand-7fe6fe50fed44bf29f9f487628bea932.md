Will fix the reported Python number-form generator duplication and test lint findings.
Will preserve the existing API and metadata-driven forms, using shared binding helpers.
Will run focused tests and the relevant lint commands; the full gate belongs to merge tests.
The generator repeats the same C float-output call for every named getter; added a regression test for shared code and retained public metadata, and replaced both list copies.
Confirmed the new shared-code regression fails before the generator change (20 implementations instead of 1). Regenerated named getters through one typed factory. mw-test cannot select Python files, so Python checks use focused unittest discovery and the Rust generator test will use mw-test.
