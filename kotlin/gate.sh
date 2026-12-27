#!/usr/bin/env bash
# Kotlin package gate: build the C library, compile Java and Kotlin, run the tests and the page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "javac is not installed"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "java is not installed"; exit 1; }
KOTLINC=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "kotlin-stdlib.jar is not in $(dirname "$KOTLINC")/../lib"; exit 1; }
STDLIB=$(readlink -f "$STDLIB")
OUT="$PWD/target/kotlin"
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/tests" "$OUT/example"
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-constants-capi
LIB="$PWD/target/release/libricemath_constants_capi.so"
[ -f "$LIB" ] || { echo "the C library was not built"; exit 1; }
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$OUT/rust_results.tsv"
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/tests" kotlin/src/test/kotlin/TestMain.kt
CP="$OUT/java:$OUT/classes:$OUT/tests:$STDLIB"
run() { RUST_RESULTS="$OUT/rust_results.tsv" java --enable-native-access=ALL-UNNAMED -Dricemath.constants.lib="$LIB" -cp "$CP" "$@"; }
for t in coverage replay errors page; do
    echo "== Kotlin test: $t"
    run TestMainKt "$t"
done
echo "== Kotlin page example"
python3 -I - "$PWD/kotlin/README.md" "$OUT/example" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[2])
code = re.search(r"## Example.*?```kotlin\n(.*?)```", text, re.S)
want = re.search(r"## Example.*?The output:\s*```text\n(.*?)```", text, re.S)
if not code or not want:
    sys.exit("the page has no example or no output")
(out / "Example.kt").write_text(code.group(1), encoding="utf-8")
(out / "expected.txt").write_text(want.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/classes" "$OUT/example/Example.kt"
run -cp "$CP:$OUT/example/classes" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin: all tests and the page example passed"
