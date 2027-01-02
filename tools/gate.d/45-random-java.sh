step "Java: generated forms are current, random-input test on a new table"
# The table is a scratch result of this gate run, never a stored fixture.
need() {
    command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }
}
need python3
need javac
need java
python3 -I tools/gen_java.py --check
JRDIR=$(mktemp -d)
nice -n 10 cargo build -q --offline --locked -j 2 -p ricemath-constants-capi
python3 -I tools/random_check.py --table "$JRDIR/random.tsv"
javac --release 22 -Xlint:all -Werror -d "$JRDIR/classes" $(find java/src/main/java java/src/test/java -name '*.java')
RICEMATH_CONSTANTS_LIB="$PWD/target/debug/libricemath_constants_capi.so" \
    RICEMATH_RANDOM_TABLE="$JRDIR/random.tsv" RICEMATH_RANDOM_REQUIRED=1 \
    java --enable-native-access=ALL-UNNAMED -cp "$JRDIR/classes" com.ricemath.constants.tests.RandomInput
rm -rf "$JRDIR"
