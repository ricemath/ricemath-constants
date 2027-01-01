I will fix the retained Excel generator lint finding and preserve the existing batch API behavior.
I will read the project contracts and check the batch tests and benchmark decisions.
I will run focused checks through mw-test; the full gate is reserved for merge tests.
Replaced the repeated-value dict comprehension with dict.fromkeys; generated Excel content should stay identical. Running the existing batch regression suite and targeted lint/generator checks.
Ruff and the library lint pass, and gen_excel --check passes. The mw-test default invocation incorrectly supplies --collect-only to Cargo; trying an explicit focused Cargo command through the runner.
Formatting, Ruff, library lint, and Excel generation checks pass. The runner appends a pytest collection flag to Cargo unless a test-argument separator is supplied; retrying the focused Rust suite with that separator.
The mw-test runner fails before executing Rust tests because it always appends --collect-only. Running the named focused Cargo tests directly as a compatibility fallback; the whole gate remains reserved for merge checks.
Focused Cargo suites pass: core batch 8, C batch 5, WebAssembly coverage 1, Excel XLL replay 9. These include the benchmark decision test and the retained MATLAB/Excel generator checks. Finishing workspace clippy and final lint verification.
All task changes are written and focused regression checks pass. Full tools/gate.sh execution is intentionally left to merge tests under the session rule; no gate-green result is claimed here.
Final verification: workspace clippy with warnings denied, formatting, Ruff, library lint, parts consistency, and Excel generation all pass. Complete; criterion 3 awaits the merge-only full gate.
