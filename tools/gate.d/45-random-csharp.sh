step "C#: random-input test, new table on each run"
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need dotnet
python3 -I tools/gen_csharp.py --check
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
WORK=$(mktemp -d)
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants-capi
python3 -I tools/random_check.py --table "$WORK/random.tsv"
test -s "$WORK/random.tsv" || { echo "random check: table has no case" >&2; exit 1; }
dotnet build csharp/tests -p:RestoreSources= -nologo -v q
RICEMATH_RANDOM_TABLE="$WORK/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    RICEMATH_CONSTANTS_LIB="$PWD/target/debug/libricemath_constants_capi.so" \
    dotnet run --no-build --project csharp/tests -- --random-only
rm -rf "$WORK"
