I will inspect the repository rules and existing native Blood table port.
I will port years in the same arithmetic order as Rust and extend native tests and replay.
I will run focused offline checks and individual integration checks, leaving the full gate to review.
The existing table/replay safeguards are intact; years and generated f32 wrappers are now ported. mw-test is incompatible with Cargo (--collect-only); direct focused Cargo checks will prove the change.
The Rust coverage test failed before the port, as required. Replay now covers every constant and supported/invalid year pair; I am resolving Blood syntax differences and generating native expectations directly from Rust tables.
Individual generators, bibliography, names, page, scope and lint checks passed. Workspace tests exposed missing C-build prerequisites in existing C/Python tests; I will build that library separately, then rerun the affected tests. Blood remains native-only.
Blood type checking now passes. A reused compiler store returned cached test results, which the existing count safeguard correctly rejected; the final native run will use a fresh isolated copy. Clippy requested a smaller Rust example function and it has been split.
C/Python prerequisite failures are resolved and their seven tests pass. The unrelated lint_script test cannot run with the launcher git shim because its intentionally thin PATH excludes Python; no test or shim is changed. Missing-Blood prerequisite rejection passed.
The fresh Blood step passed: 16/16 tests, zero skips/refusals/cache, zero lint findings, 39809 Rust comparison lines and every corruption rejection. Recorded array membership as a language-library enhancement with a small example; no compiler faults or omitted functions.
