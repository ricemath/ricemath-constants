step "Blood: native package, unit tests and lint"
command -v blood >/dev/null 2>&1 || { echo "ERROR: the tool blood is missing"; exit 1; }
python3 -I tools/oracle/blood_package.py --check
# Always verify a fresh workspace; never reuse or copy the compiler store.
python3 -I - <<'PY'
from pathlib import Path
import shutil
import tempfile

work = Path("target/blood/work")
work.parent.mkdir(parents=True, exist_ok=True)
if work.exists():
    previous = Path(tempfile.mkdtemp(prefix="previous-", dir=work.parent))
    work.rename(previous / "work")
shutil.copytree("blood", work, ignore=shutil.ignore_patterns(".blood"))
PY
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test --engine native)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood lint)
(cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build check.main -o check-entry)
