#!/bin/sh
# Gate step for ada/: build with all warnings as errors, run the tests, replay the fixtures.
# A missing tool stops the step; it is never skipped.
set -eu
cd "$(dirname "$0")/.."
for tool in gprbuild cargo; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "ada gate: the tool $tool is not installed; the step cannot be skipped" >&2
        exit 1
    fi
done
if [ "${1:-}" = "--check-tools" ]; then
    exit 0
fi
# The project files set -gnatwa -gnatwe: each warning is an error.
gprbuild -P ada/ricemath_constants.gpr -p -j2 -q
gprbuild -P ada/tests/ricemath_constants_tests.gpr -p -j2 -q
target/ada/tests/test_library
RESULTS=$(mktemp)
trap 'rm -f "$RESULTS"' EXIT
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$RESULTS"
target/ada/tests/replay tests/data "$RESULTS"
