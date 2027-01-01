Implement the lookup Blood port from the existing Rust operations and error checks.
Read repository rules, exactness specifications, and existing Blood package before editing.
Extend native tests and replay coverage, then run focused offline validation.
Inspected Rust lookup and native replay: implement bytewise ASCII matching and alias precedence without numeric forms.
Added failing Rust replay coverage assertion and initial native implementation; mw-test is incompatible with this Rust checkout (--collect-only), so use direct bounded cargo commands.
Implemented five lookup exports, generated alias data/native tests, replay cases and coverage rejection checks; compiling the fresh Blood workspace next.
Fresh Blood check passes and both Rust example tests pass; native execution and full workspace tests are running.
All 22 Blood tests passed live; changed list to a native std.Iter implementation to preserve iterator semantics, now validating it.
Workspace run found three prerequisite/environment failures: missing shared C build and lint-script restricted PATH cannot find python3; building C and rerunning focused targets. Generator and page checks are running.
Full replay matched 40,335 lines and every corruption check passed; C binding failures pass after their prerequisite build. Finishing a clean rerun with all aliases and actual function names.
Native fresh run: 22/22 tests executed, zero skipped/refused, zero Blood lint findings. Fixed Rust example clippy findings without allowances; all language lints passed.
Final replay matched 40,348 lines; all missing-function, unknown-function, duplicate, malformed and altered-result checks passed below one second per process. Remaining workspace limitation is the existing lint_script restricted-PATH test.
Final checks: workspace passes with the one existing lint-script environment failure excluded; clippy, Rust example tests, all generators, bibliography, pages, native restrictions and language lints pass. Whole gate was not run as instructed; unrelated standalone language builds/replays remain merge checks.
Completed all five lookup functions with no omissions or suspected compiler faults; final files are scoped to the Blood port, example, oracle tools, changelog part and required worker notes.
Node Excel coverage was attempted and needs the generated wasm/js/constants.wasm prerequisite; checking the declared wasm build commands before the final report.
Final review: five exports are implemented, replay matches 40,348 Rust cases, and source diff is clean. No function omissions, new compiler-fault sections, external sources, Petri changes, or board/log reads. The full workspace limitation is tests/lint_script.rs with the launcher git wrapper under a PATH that lacks python3; the workspace rerun excluding that existing test passes.
