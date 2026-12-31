Implement number forms for lookup, named, and years only.
Read repository contracts, inspect generator output, and complete module lists.
Preserve existing functions and fixtures; run focused Rust tests and lint checks.
Whole gate is reserved for merge tests by the task instructions.
Generated all three lists; no placeholders. CodeGraph index is empty, so source reads use the filesystem.
Reviewed plain functions: all use table lookups or case-dependent year selection, so none qualifies for an exact formula.
Focused wrapper already supplies offline Cargo flags; initial duplicated flags failed before compilation. Retry without duplicate options.
Exported year forms and clarified missing uncertainty forms. Generated and focused tests pass: 28 unit tests plus error-parity integration test.
Workspace clippy, lint-standard checker, and ruff passed. Added complete-list and all-constants/all-adjustments edge coverage; focused fixtures run next.
