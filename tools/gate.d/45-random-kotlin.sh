step "Kotlin: generated forms are current, random-input test on a new table"
# The table is a scratch result of this gate run, never a stored fixture.
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need kotlinc
need javac
need java
python3 -I tools/gen_kotlin.py --check
KRDIR=$(mktemp -d)
KOTLINC=$(readlink -f "$(command -v kotlinc)")
STDLIB=$(readlink -f "$(dirname "$KOTLINC")/../lib/kotlin-stdlib.jar")
nice -n 10 cargo build -q --offline --locked -j 2 -p ricemath-constants-capi
python3 -I tools/random_check.py --table "$KRDIR/random.tsv"
mkdir -p "$KRDIR/java" "$KRDIR/classes" "$KRDIR/tests"
javac --release 22 -d "$KRDIR/java" $(find java/src/main/java -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$KRDIR/java" -d "$KRDIR/classes" $(find kotlin/src/main/kotlin -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$KRDIR/java:$KRDIR/classes" -d "$KRDIR/tests" $(find kotlin/src/test/kotlin -name '*.kt')
RICEMATH_RANDOM_TABLE="$KRDIR/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    java --enable-native-access=ALL-UNNAMED \
    -Dricemath.constants.lib="$PWD/target/debug/libricemath_constants_capi.so" \
    -cp "$KRDIR/java:$KRDIR/classes:$KRDIR/tests:$STDLIB" TestMainKt random
rm -rf "$KRDIR"
