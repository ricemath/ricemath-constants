step "Perl: CPAN archive tests outside the repository"
python3 -I tools/gen_perl.py
CPAN_DIR=$(mktemp -d)
cp -R perl "$CPAN_DIR/package"
(
    cd "$CPAN_DIR/package"
    perl Makefile.PL
    prove -l t/05-metadata.t
    make distcheck
    make dist
)
mkdir -p "$CPAN_DIR/unpacked"
tar -xzf "$CPAN_DIR"/package/Math-RiceMath-Constants-*.tar.gz -C "$CPAN_DIR/unpacked"
CPAN_LIB="$PWD/target/debug/libricemath_constants_capi.so"
(
    cd "$CPAN_DIR"/unpacked/Math-RiceMath-Constants-*
    perl Makefile.PL
    RICEMATH_CONSTANTS_LIB="$CPAN_LIB" make test
)
echo "CPAN ARCHIVE GREEN"
