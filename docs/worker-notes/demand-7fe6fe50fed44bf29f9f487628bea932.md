Will fix the reported Python number-form generator duplication and test lint findings.
Will preserve the existing API and metadata-driven forms, using shared binding helpers.
Will run focused tests and the relevant lint commands; the full gate belongs to merge tests.
The generator repeats the same C float-output call for every named getter; added a regression test for shared code and retained public metadata, and replaced both list copies.
Confirmed the new shared-code regression fails before the generator change (20 implementations instead of 1). Regenerated named getters through one typed factory. mw-test cannot select Python files, so Python checks use focused unittest discovery and the Rust generator test will use mw-test.
The seven focused number-form tests pass after sharing the getter implementation. Ruff issues introduced during the refactor are fixed; strict mypy found an optional docstring in the new test, now handled. The mw-test Rust path selection failed in its runner; trying its Cargo test selector.
The full Python package replay exposed a source-level coverage check requiring literal C export names. Changed factory bindings to take each full export name so coverage remains meaningful without relaxing it. Workspace Clippy and formatting passed; final package replay follows.
