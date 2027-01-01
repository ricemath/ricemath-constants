I will inspect the required repository rules and existing Blood lookup implementation.
I will port only the first named group and preserve Rust behavior and replay parity.
I will use native Blood tests and focused repository checks, without running the whole gate.

The merged named implementation and replay are present; I am checking the legacy isolation assertion before the authorized correction.

Confirmed the failing isolation test and changed only its authorized assertion; all other native restrictions remain in force.

The focused wrapper repeated Cargo flags; rerunning it with only the named test path. Blood source and oracle checks passed; fresh native compilation is running.

Fresh Blood check, all 35 native tests, lint, and build passed; the Rust reference example passed all three tests. The wrapper needs --full to avoid pytest collection for Rust.

All eight package tests and 21 focused regression tests passed. Generator, page, language coverage and lint checks passed; no compiler omission or fault was needed.
Finished: the authorized isolation assertion is fixed; 35 native Blood tests, 55 focused Rust tests, 40,438 replay cases, source restrictions, generators, pages, language coverage, lint and workspace Clippy passed. No named form was omitted and no compiler fault was found. The full workspace test suite, whole gate, unpacked-package tests, cross-target checks and unrelated language runtime/packaging/lint checks were not run under the session's focused-check restriction; merge validation owns those checks.
