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
