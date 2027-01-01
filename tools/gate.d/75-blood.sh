step "Blood: fresh native checks, live unit counts and bitwise reference replay"
command -v blood >/dev/null 2>&1 || { echo "ERROR: the tool blood is missing"; exit 1; }
python3 -I tools/blood_gate.py
python3 -I tools/oracle/blood_package.py --check
# Remove all prior tables and compiler stores before generating the Rust reference.
python3 -I - <<'PY'
from pathlib import Path
import shutil

root = Path("target/blood")
if root.exists():
    shutil.rmtree(root)
root.mkdir(parents=True)
shutil.copytree("blood", root / "work", ignore=shutil.ignore_patterns(".blood"))
PY
nice -n 10 cargo run --offline --locked -j 2 --quiet --example blood_table > target/blood/table.tsv
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
BLOOD_RESULT=$(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test 2>&1) || { printf '%s\n' "$BLOOD_RESULT"; exit 1; }
printf '%s\n' "$BLOOD_RESULT"
printf '%s\n' "$BLOOD_RESULT" | python3 -I tools/blood_gate.py --counts
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood lint)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build check.main -o ../check-main)
python3 -I blood/check/replay.py target/blood/check-main
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build example.main -o ../example-main)
python3 -I tools/blood_gate.py --example target/blood/example-main
python3 -I tools/blood_gate.py --self-test
git check-ignore blood/.blood/probe blood/constants/.blood/probe blood/check/.blood/probe
