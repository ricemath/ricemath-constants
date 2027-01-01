I will fix the reported random-check lint and typing findings without changing its behavior.
I will read the repository specifications, inspect the affected code, and simplify where possible.
I will run focused tests and the applicable lint checks; the whole gate belongs to merge testing.
Reproduced five Pyright errors and both Refurb findings; focused Rust contract tests are starting before edits.
The existing task implementation is present; repairs will stay in the checker and preserve its retry and comparison contracts.
Corrected tuple-key typing, removed redundant conversions and the inline suppression, and made retry exits explicit.
The mw-test wrapper injects unsupported Cargo arguments (--collect-only); running the same focused Rust target directly as a fallback.
Ruff's gate config enables S311 while the post-check does not; scoped the seeded numerical PRNG exception to the gate config instead of an inline noqa.
All six focused Rust contracts passed in 0.59 seconds; self-test, Ruff, Pyright, Refurb, format, lint-standard, and workspace Clippy checks passed.
Completed the reported post-check repairs with no new functions; full gate remains reserved for merge testing as instructed.
