step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "C library: parts list and pkg-config file"
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-constants-capi "$BASICS_DIR/capi.cdx.json"
test -s "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/ricemath_constants.h "$BASICS_DIR/pkg/include/"
cp target/debug/libricemath_constants_capi.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_constants_capi
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --exists ricemath_constants_capi
# shellcheck disable=SC2046
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" ${CC:-cc} -std=c99 -Wall -Wextra -pedantic -Werror \
    capi/tests/smoke.c $(PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_constants_capi) \
    -Wl,-rpath,"$BASICS_DIR/pkg/lib" -o "$BASICS_DIR/smoke"
"$BASICS_DIR/smoke"
rm -rf "$BASICS_DIR"
