#!/usr/bin/env bash
# Visual Basic: build the C library, build the example and the tests, run both, check the page example.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."
ROOT=$PWD
OUT="$ROOT/target/vb"
mkdir -p "$OUT/nosrc"
cargo build --release --offline --locked -p ricemath-constants-capi
test -f target/release/libricemath_constants_capi.so
# The replay data: the same command as the C# step, with its output here.
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$OUT/rust_results.tsv"
export RICEMATH_CONSTANTS_LIB="$ROOT/target/release/libricemath_constants_capi.so"
for P in vb/tests/RiceMath.Constants.Vb.Tests.vbproj vb/example/Example.vbproj; do
    dotnet build "$P" -c Release -warnaserror -nologo -v q "-p:RestoreSources=$OUT/nosrc"
done
RUST_RESULTS="$OUT/rust_results.tsv" dotnet "$OUT/bin/RiceMath.Constants.Vb.Tests/Release/net10.0/RiceMath.Constants.Vb.Tests.dll" | tee "$OUT/test.log"
grep -Eq '^[1-9][0-9]* checks, 0 failures$' "$OUT/test.log" || { echo "Visual Basic: a test failed"; exit 1; }
# The example of the page: the code must equal the example program; the output must equal the page.
python3 -I - "$ROOT/vb/README.md" "$OUT" <<'PY'
import re, sys
page = open(sys.argv[1], encoding="utf-8").read()
sec = page.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", sec, re.S).group(1)
out = re.search(r"The output:\n\n```text\n(.*?)```", sec, re.S).group(1)
open(sys.argv[2] + "/example.page.vb", "w").write(code)
open(sys.argv[2] + "/example.expected", "w").write(out)
PY
diff "$OUT/example.page.vb" vb/example/Program.vb
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example.actual"
diff "$OUT/example.expected" "$OUT/example.actual"
echo "Visual Basic package: ok"
