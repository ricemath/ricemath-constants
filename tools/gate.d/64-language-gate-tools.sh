step "Language gates: missing tools fail"
BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$BIN"
for NAME in bash dirname readlink; do
    ln -sf "$(command -v "$NAME")" "$BIN/$NAME"
done
RED=0
for ENTRY in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
    set -- $ENTRY
    SCRIPT=$1
    TOOL=$2
    OUTPUT=$(PATH="$BIN" bash "$SCRIPT/gate.sh" 2>&1) && STATUS=0 || STATUS=$?
    if [ "$STATUS" -ne 1 ] || ! printf '%s\n' "$OUTPUT" | grep -Fxq "MISSING TOOL: $TOOL"; then
        echo "Language gate check failed: $SCRIPT (status $STATUS)" >&2
        RED=1
    fi
done
if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
    echo "Language gate check found skipped-tool text" >&2
    RED=1
fi
if [ "$RED" -ne 0 ]; then
    exit 1
fi
echo "Language gates: missing-tool checks passed"
