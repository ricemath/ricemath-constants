Implement the random C input table checker and explicit coverage of header functions.
Read repository requirements and number-form contracts before changes.
Add reproducibility, rejection, failure, and gate-step tests in Rust.
Run focused checks and lint commands; the full gate is reserved for merge tests.
Header inspection found status-plus-output ABI, paired uncertainty outputs, and no ratio exports; random integer indices will use repository tables. Added the initial failing Rust contract test.
- 2027-01-01T16:47:31Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-96266fbaacf046b989dde5a3a71890fa.md, tests/random_inputs.rs, tools/random_inputs.d/findings.tsv, tools/random_inputs.d/not-drawn.tsv, tools/random_inputs.d/ranges.tsv.
Implemented header classification, bit table cells, seeded draws, C calls, form comparisons, bounded retries and executable stand-in contracts. mw-test incorrectly adds pytest --collect-only to cargo; running the focused Rust test directly as a fallback.
Focused Rust contract test passes. Refactored the checker to satisfy Python lint complexity limits; selector domains are generated from spec tables, retaining all current constants for plain lookup and common valid constants across year draws.
Real C run passed 14,600 cases for 73 exports with no findings or missing input sources. Six Rust tests passed in 0.54 s, including fresh and explicit-seed tables and a CLI stand-in failure. Added the usage and format page; next run lint and gate-boundary edge cases.
All requested lint commands passed, including workspace clippy with warnings denied. The isolated gate part passed a fresh 14,600-case C run. Strengthened stand-in checks for signed zero, uncertainty validity and exact/native limits, and gate rejection of header-only tables.
