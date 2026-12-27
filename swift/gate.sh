#!/usr/bin/env bash
# Swift package: build the C library, run the XCTest tests and the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
ROOT=$PWD
OUT="$ROOT/target/swift"
mkdir -p "$OUT"
cargo build --release --offline --locked -p ricemath-constants-capi
test -f target/release/libricemath_constants_capi.so
# The replay data: the same command as the Java step, with its output here.
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$OUT/rust_results.tsv"
LINK=(-Xlinker -L -Xlinker "$ROOT/target/release" -Xlinker -rpath -Xlinker "$ROOT/target/release")
RUST_RESULTS="$OUT/rust_results.tsv" swift test --package-path swift --scratch-path "$OUT" \
    -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$OUT/test.log"
grep -Eq 'Executed [1-9][0-9]* tests?, with 0 failures' "$OUT/test.log" \
    || { echo "Swift: no executed test, or a test failed"; exit 1; }
if grep -Eq 'skipped|SKIPPED' "$OUT/test.log"; then echo "Swift: a test was skipped"; exit 1; fi
# The example of the page: the code must equal the example program; the output must equal the page.
python3 -I - "$ROOT/swift/README.md" "$OUT" <<'PY'
import re, sys
page = open(sys.argv[1], encoding="utf-8").read()
sec = page.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", sec, re.S).group(1)
out = re.search(r"The output:\n\n```text\n(.*?)```", sec, re.S).group(1)
open(sys.argv[2] + "/example.page.swift", "w").write(code)
open(sys.argv[2] + "/example.expected", "w").write(out)
PY
diff "$OUT/example.page.swift" swift/Sources/RiceMathConstantsExample/main.swift
swift build --package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors "${LINK[@]}" --product RiceMathConstantsExample
"$OUT/debug/RiceMathConstantsExample" > "$OUT/example.actual"
diff "$OUT/example.expected" "$OUT/example.actual"
echo "Swift package: ok"
