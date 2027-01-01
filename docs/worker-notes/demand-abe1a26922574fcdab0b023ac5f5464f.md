I will fix the retained Excel generator lint finding and preserve the existing batch API behavior.
I will read the project contracts and check the batch tests and benchmark decisions.
I will run focused checks through mw-test; the full gate is reserved for merge tests.
Replaced the repeated-value dict comprehension with dict.fromkeys; generated Excel content should stay identical. Running the existing batch regression suite and targeted lint/generator checks.
Ruff and the library lint pass, and gen_excel --check passes. The mw-test default invocation incorrectly supplies --collect-only to Cargo; trying an explicit focused Cargo command through the runner.
Formatting, Ruff, library lint, and Excel generation checks pass. The runner appends a pytest collection flag to Cargo unless a test-argument separator is supplied; retrying the focused Rust suite with that separator.
