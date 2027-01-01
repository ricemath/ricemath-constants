Review the two reported Ruff RUF100 findings in the existing Blood integration.
Remove only unused S603 suppressions, preserving runtime behavior and gate checks.
Run focused lint and relevant Rust integration tests; do not run the full gate.
Reproduced both RUF100 failures and removed the two unused directives without changing subprocess behavior.
Ruff passes; Blood guard self-tests, gate-scope self-test and nine Rust integration tests pass. The Blood gate step and workspace tests are running.
