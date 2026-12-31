step "Java: one jar with the native library, replay from the jar, version of pom.xml"
python3 -I - <<'PY'
import re
import sys
import tomllib
from pathlib import Path
import xml.etree.ElementTree as ET
cargo = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
pom = ET.parse("java/pom.xml").getroot().findtext("{*}version")
if pom != cargo:
    sys.exit(f"java/pom.xml version {pom} differs from Cargo.toml version {cargo}")
PY
command -v jar >/dev/null 2>&1 || { echo "jar is not installed"; exit 1; }
JARDIR=$(mktemp -d)
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) JAR_PLATFORM=linux-x86_64 ;;
  Linux-aarch64|Linux-arm64) JAR_PLATFORM=linux-aarch64 ;;
  Darwin-x86_64) JAR_PLATFORM=macos-x86_64 ;;
  Darwin-arm64) JAR_PLATFORM=macos-aarch64 ;;
  *) echo "no Java platform folder for this machine"; exit 1 ;;
esac
case "$JAR_PLATFORM" in
  macos-*) JAR_FILE=libricemath_constants_capi.dylib ;;
  *) JAR_FILE=libricemath_constants_capi.so ;;
esac
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$JARDIR/rust_results.tsv"
nice -n 10 cargo build -q --offline --locked -j 2 -p ricemath-constants-capi
mkdir -p "$JARDIR/classes/native/$JAR_PLATFORM" "$JARDIR/classes/META-INF" "$JARDIR/tests"
cp "target/debug/$JAR_FILE" "$JARDIR/classes/native/$JAR_PLATFORM/"
cp LICENSE-MIT LICENSE-APACHE NOTICE "$JARDIR/classes/META-INF/"
javac --release 22 -Xlint:all -Werror -d "$JARDIR/classes" $(find java/src/main/java -name '*.java')
jar --create --file "$JARDIR/constants.jar" -C "$JARDIR/classes" .
javac --release 22 -Xlint:all -Werror -cp "$JARDIR/constants.jar" -d "$JARDIR/tests" $(find java/src/test/java -name '*.java')
env -u RICEMATH_CONSTANTS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    RUST_RESULTS="$JARDIR/rust_results.tsv" java --enable-native-access=ALL-UNNAMED \
    -cp "$JARDIR/constants.jar:$JARDIR/tests" com.ricemath.constants.tests.Main
rm -rf "$JARDIR"
