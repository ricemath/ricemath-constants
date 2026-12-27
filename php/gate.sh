#!/usr/bin/env bash
# PHP package gate: generated file, syntax, tests, replay and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "the PHP extension ffi is not loaded"; exit 1; }
echo "== PHP: declarations, library, replay data"
python3 -I tools/gen_php.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-constants-capi
mkdir -p target/php
# Same command as the Java step of tools/gate.sh; the output goes to target/php/.
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > target/php/rust_results.tsv
export RICEMATH_CONSTANTS_LIB="$PWD/target/release/libricemath_constants_capi.so"
echo "== PHP: syntax"
while IFS= read -r f; do php -l "$f" >/dev/null; done < <(find php/src php/tests -name '*.php' | sort)
echo "== PHP: tests"
PHP="php -d ffi.enable=1 -d error_reporting=-1"
$PHP php/tests/coverage.php
# A header with one more function must fail the coverage test and name the function.
sed 's/^#endif \/\* RICEMATH_CONSTANTS_H \*\//int32_t rm_constants_extra_probe(double *out, rm_constants_detail *detail);\n&/' \
    capi/include/ricemath_constants.h > target/php/probe.h
if probe_out=$(RICEMATH_HEADER="$PWD/target/php/probe.h" $PHP php/tests/coverage.php 2>&1); then
    echo "coverage did not fail for a function with no method"; exit 1
fi
echo "$probe_out" | grep -q 'extraProbe' || { echo "coverage did not name the function"; exit 1; }
$PHP php/tests/replay.php target/php/rust_results.tsv
$PHP php/tests/errors.php
$PHP php/tests/loader.php
$PHP php/tests/page.php target/php
echo "PHP: ok"
