#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
step() { printf '\n== %s\n' "$1"; }
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export RUSTUP_AUTO_INSTALL=0
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_spec_functions.py
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "Made files: generated table and fixtures are current"
python3 -I tools/gen_table.py --check
python3 -I tools/oracle/codata_relations.py --check
python3 -I tools/oracle/named_constants.py --check
python3 -I tools/oracle/earlier_years.py --check
step "Made files: release files and validation report"
python3 -I tools/check_release_files.py
python3 -I tools/validation_report.py --check
python3 -I tools/gen_capi.py --check
step "Made files: third-party licence texts in NOTICE and its copies"
python3 -I tools/third_party_notices.py --check
for f in NOTICE LICENSE-MIT LICENSE-APACHE; do
  cmp -s "$f" "wasm/js/$f" || { echo "wasm/js/$f differs from the root $f"; exit 1; }
done
step "Made files: bibliography register"
python3 -I tools/bibliography.py --check
step "Made files: generators of the languages"
python3 -I tools/gen_go.py --check
python3 -I tools/gen_perl.py --check
python3 -I tools/gen_matlab.py --check
python3 -I tools/gen_cobol.py --check
step "Made files: exact numbers"
python3 -I tools/test_check_exact_numbers.py
python3 -I tools/check_exact_numbers.py
step "crate package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff", "spec/aliases.tsv"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
step "crate package: tests run from the unpacked package, with no python3, node or git"
python3 -I - <<'EOF2'
"""Unpack the .crate file in a new folder and run `cargo test` there with a thin PATH."""
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.getcwd()
PATCH = 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
CRATE_GLOB = os.path.join(ROOT, "target", "package", "ricemath-constants-*.crate")
for old in glob.glob(CRATE_GLOB):
    os.remove(old)
pack = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline",
                       "--config", PATCH, "-p", "ricemath-constants"],
                      capture_output=True, text=True)
if pack.returncode != 0:
    sys.exit("package test: cargo package failed:\n" + pack.stdout + pack.stderr)
crates = glob.glob(CRATE_GLOB)
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
tmp = tempfile.mkdtemp(prefix="package-test-")
try:
    bin_dir = os.path.join(tmp, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found is None:
            sys.exit(f"package test: {tool} not found")
        os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        script = os.path.join(bin_dir, tool)
        with open(script, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, 0o755)
    unpack = os.path.join(tmp, "unpacked")
    os.mkdir(unpack)
    with tarfile.open(crates[0]) as tar:
        tar.extractall(unpack, filter="data")
    dirs = glob.glob(os.path.join(unpack, "ricemath-constants-*"))
    if len(dirs) != 1:
        sys.exit("package test: the .crate file has no single top folder")
    pkg = dirs[0]
    vendor = os.path.join(pkg, "vendor", "generated")
    os.makedirs(vendor)
    shutil.copytree(os.path.join(ROOT, "vendor", "generated", "num-core"),
                    os.path.join(vendor, "num-core"))
    env = {"PATH": bin_dir, "HOME": os.environ.get("HOME", tmp),
           "CARGO_TARGET_DIR": os.path.join(ROOT, "target", "package-test"),
           "CARGO_NET_OFFLINE": "true", "RUSTUP_AUTO_INSTALL": "0"}
    for name in ("CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"):
        if name in os.environ:
            env[name] = os.environ[name]
    run = subprocess.run(["cargo", "test", "--offline", "--config", PATCH],
                         cwd=pkg, env=env, capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit("package test: cargo test failed in the unpacked package:\n" + run.stdout + run.stderr)
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran in the unpacked package")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
EOF2
step "Lint: lint standard v1, tables, exceptions, ruff"
python3 -I tools/lint/check_lints.py
command -v ruff >/dev/null 2>&1 || { echo "gate: ruff is not installed" >&2; exit 1; }
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
nice -n 10 cargo fmt --all --check
step "cargo clippy: the whole workspace"
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
step "cargo test: the whole workspace"
nice -n 10 cargo test --offline --locked -j 2 --workspace
step "no_std: the library builds without the standard library"
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants --target thumbv7em-none-eabihf
step "ARM64: the tests of the library under the emulator"
if [ "${RICEMATH_ARM64:-}" = 1 ]; then
    for tool in qemu-aarch64 aarch64-linux-gnu-gcc; do
        command -v "$tool" >/dev/null 2>&1 || { echo "gate: missing tool: $tool" >&2; exit 1; }
    done
    if ! rustup target list --installed | grep -qx aarch64-unknown-linux-gnu; then
        echo "gate: missing Rust target: aarch64-unknown-linux-gnu" >&2
        exit 1
    fi
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
        nice -n 10 cargo test --offline --locked -j 2 -p ricemath-constants --target aarch64-unknown-linux-gnu
else
    echo "ARM64 tests: not run here, they run in the release gate"
fi
step "C library: smoke test and the example of docs/c-api.md"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants-capi
CAPI_DIR=$(mktemp -d)
trap 'rm -rf "$CAPI_DIR"' EXIT
python3 -I tools/gen_capi.py --extract "$CAPI_DIR"
CAPI_LIB=target/debug/libricemath_constants_capi.a
CAPI_CC="${CC:-cc} -std=c99 -Wall -Wextra -pedantic -Werror -Icapi/include"
$CAPI_CC capi/tests/smoke.c "$CAPI_LIB" -lpthread -ldl -lm -o "$CAPI_DIR/smoke"
"$CAPI_DIR/smoke"
$CAPI_CC "$CAPI_DIR/example.c" "$CAPI_LIB" -lpthread -ldl -lm -o "$CAPI_DIR/example"
"$CAPI_DIR/example" > "$CAPI_DIR/example.actual"
diff "$CAPI_DIR/example.expected" "$CAPI_DIR/example.actual"
step "WebAssembly: package build, JavaScript types, fixtures under Node"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants-wasm --target wasm32-unknown-unknown --release
WASM_DIR=$(mktemp -d)
cp target/wasm32-unknown-unknown/release/ricemath_constants_wasm.wasm wasm/js/constants.wasm
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$WASM_DIR/rust_results.tsv"
(cd wasm/js && tsc --noEmit --strict --target es2022 --module nodenext --moduleResolution nodenext test/types.ts)
node wasm/js/test/replay.mjs "$WASM_DIR/rust_results.tsv"
rm -rf "$WASM_DIR"
step "Excel: add-in generated files, strict TypeScript, eslint, fixtures under Node"
python3 -I tools/gen_excel.py --check
# The JS tools folder is linked for this run only; excel/node_modules is never committed.
RICEMATH_JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools/node_modules}"
rm -f excel/node_modules
if [ -d "$RICEMATH_JS_TOOLS/node_modules" ]; then
    ln -s "$RICEMATH_JS_TOOLS/node_modules" excel/node_modules
else
    ln -s "$RICEMATH_JS_TOOLS" excel/node_modules
fi
(cd excel && tsc -p tsconfig.json)
[ -x excel/node_modules/.bin/eslint ] || { echo "eslint is not installed"; exit 1; }
(cd excel && node_modules/.bin/eslint .)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$PWD/target/excel_rust_results.tsv"
node excel/test/replay.ts "$PWD/target/excel_rust_results.tsv"
node excel/test/coverage.ts
rm -f excel/node_modules
step "Python: package ruff, mypy, fixtures, 4 threads"
PY_LIB="$PWD/target/debug/libricemath_constants_capi.so"
PY_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$PY_DIR/rust_results.tsv"
if command -v ruff >/dev/null 2>&1; then (cd python && ruff check .); fi
command -v mypy >/dev/null 2>&1 || { echo "GATE FAILED: mypy is missing; install mypy to check the Python types" >&2; exit 1; }
(cd python && mypy --strict pyrmathconstants tests)
PYRMATHCONSTANTS_LIB="$PY_LIB" RUST_RESULTS="$PY_DIR/rust_results.tsv" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    python3 -m unittest discover -s python/tests
PYRMATHCONSTANTS_LIB="$PY_LIB" PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 python3 -m doctest python/pyrmathconstants/__init__.py
rm -rf "$PY_DIR"
step "Ada: library gprbuild with warnings as errors, tests, fixture replay"
sh tools/ada_gate.sh
step "Go: package gofmt, vet, golangci-lint, build, tests with the race detector"
for GO_TOOL in go gofmt golangci-lint; do
    command -v "$GO_TOOL" >/dev/null 2>&1 || { echo "$GO_TOOL is not installed"; exit 1; }
done
GO_UNFORMATTED=$(cd go && gofmt -l .)
test -z "$GO_UNFORMATTED" || { echo "gofmt would change: $GO_UNFORMATTED"; exit 1; }
(cd go && go vet ./... && golangci-lint run -c .golangci.yml ./... && go build ./... && go test -race -count=1 ./...)
step "Fortran: package fpm build and tests against the C library"
command -v gfortran >/dev/null 2>&1 || { echo "gfortran is not installed"; exit 1; }
command -v fpm >/dev/null 2>&1 || { echo "fpm is not installed"; exit 1; }
FORTRAN_LIB_DIR="$PWD/target/debug"
(cd fortran && fpm test --link-flag "-L$FORTRAN_LIB_DIR -Wl,-rpath,$FORTRAN_LIB_DIR")
step "Perl: package perl -c, perlcritic, podchecker, prove"
for tool in perl perlcritic podchecker prove; do
    command -v "$tool" >/dev/null 2>&1 || { echo "$tool is not installed"; exit 1; }
done
if ! perl -MFFI::Platypus -MFFI::CheckLib -e1 >/dev/null 2>&1 && [ -d "$HOME/perl5/lib/perl5" ]; then
    PERL5LIB="$HOME/perl5/lib/perl5:$(ls -d "$HOME"/perl5/lib/perl5/*-linux*/ 2>/dev/null | tr '\n' ':')${PERL5LIB:-}"
    export PERL5LIB
fi
perl -MFFI::Platypus -MFFI::CheckLib -e1 || { echo "FFI::Platypus or FFI::CheckLib is not installed"; exit 1; }
PERL_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$PERL_DIR/rust_results.tsv"
for file in $(find perl/lib -name '*.pm'); do perl -Iperl/lib -c "$file"; podchecker "$file"; done
perlcritic --profile perl/.perlcriticrc perl/lib perl/t perl/Makefile.PL
(cd perl && RICEMATH_CONSTANTS_LIB="$PY_LIB" RUST_RESULTS="$PERL_DIR/rust_results.tsv" prove -l t)
rm -rf "$PERL_DIR"
step "XLL: add-in Windows build, exports, registration data, fixtures replay"
command -v x86_64-w64-mingw32-objdump >/dev/null 2>&1 || { echo "x86_64-w64-mingw32-objdump is not installed"; exit 1; }
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-constants-xll --target x86_64-pc-windows-gnu --release
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-constants-xll --target x86_64-pc-windows-gnu -- -D warnings
XLL_DLL=target/x86_64-pc-windows-gnu/release/ricemath_constants_xll.dll
XLL_EXPORTS=$(x86_64-w64-mingw32-objdump -p "$XLL_DLL")
for sym in xlAutoOpen xlAutoClose xlAutoFree12 xlAddInManagerInfo12 rm_xll_value rm_xll_change_in_sigma rm_xll_faraday; do
    printf '%s\n' "$XLL_EXPORTS" | grep -q "[[:space:]]$sym\$" || { echo "XLL export missing: $sym"; exit 1; }
done
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-constants-xll
step "MATLAB: package for MATLAB and Octave, MEX build, tests under Octave"
command -v octave >/dev/null 2>&1 || { echo "octave is not installed"; exit 1; }
command -v mkoctfile >/dev/null 2>&1 || { echo "mkoctfile is not installed"; exit 1; }
MAT_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$MAT_DIR/rust_results.tsv"
octave --no-gui --norc --eval "addpath('$PWD/matlab'); build('$PWD/$CAPI_LIB', '$MAT_DIR')" >/dev/null
RICEMATH_ROOT="$PWD" RUST_RESULTS="$MAT_DIR/rust_results.tsv" \
    octave --no-gui --norc --eval "addpath('$MAT_DIR'); addpath('$PWD/matlab'); addpath('$PWD/matlab/tests'); run('$PWD/matlab/tests/test_constants.m')"
rm -rf "$MAT_DIR"
step "COBOL: binding GnuCOBOL 3 or later, fixtures replayed through the C library"
command -v cobc >/dev/null 2>&1 || { echo "cobc (GnuCOBOL 3 or later) is not installed"; exit 1; }
COBC_MAJOR=$(cobc --version | sed -n '1s/.*) \([0-9][0-9]*\)\..*/\1/p')
test "${COBC_MAJOR:-0}" -ge 3 || { echo "cobc is older than GnuCOBOL 3"; exit 1; }
COBOL_DIR=$(mktemp -d)
cobc -x -free -fstatic-call -Wall -I cobol/copy -o "$COBOL_DIR/replay" cobol/tests/replay.cob \
    target/debug/libricemath_constants_capi.a -lpthread -ldl -lm
"$COBOL_DIR/replay" tests/data
cobc -x -free -fstatic-call -Wall -I cobol/copy -o "$COBOL_DIR/example" cobol/example/example.cob \
    target/debug/libricemath_constants_capi.a -lpthread -ldl -lm
"$COBOL_DIR/example" > "$COBOL_DIR/example.actual"
diff cobol/example/example.expected "$COBOL_DIR/example.actual"
rm -rf "$COBOL_DIR"
step "C#: package build, format, tests with 4 threads"
command -v dotnet >/dev/null 2>&1 || { echo "dotnet is not installed"; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
CS_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$CS_DIR/rust_results.tsv"
dotnet build csharp/tests -p:RestoreSources= -nologo -v q
dotnet format csharp/tests/RiceMath.Constants.Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Constants.csproj --verify-no-changes --no-restore
RICEMATH_CONSTANTS_LIB="$PWD/target/debug/libricemath_constants_capi.so" RUST_RESULTS="$CS_DIR/rust_results.tsv" \
    dotnet run --no-build --project csharp/tests
rm -rf "$CS_DIR"
step "R: package install over the C library, testthat, fixtures replayed"
export PATH="$HOME/.local/rlang/bin:$PATH"
command -v Rscript >/dev/null 2>&1 || { echo "Rscript (R) is not installed"; exit 1; }
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' || { echo "the R package testthat is not installed"; exit 1; }
R_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$R_DIR/rust_results.tsv"
cp -R r "$R_DIR/pkg"
mkdir "$R_DIR/lib"
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIB="$PWD/target/debug/libricemath_constants_capi.a" \
    R CMD INSTALL --no-docs --library="$R_DIR/lib" "$R_DIR/pkg" > "$R_DIR/install.log" 2>&1 || { cat "$R_DIR/install.log"; exit 1; }
RUST_RESULTS="$R_DIR/rust_results.tsv" RICEMATH_ROOT="$PWD" R_LIBS="$R_DIR/lib" \
    Rscript -e 'library(testthat); library(ricemathconstants); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
rm -rf "$R_DIR"
step "Java: package javac, tests with 4 threads, javadoc"
command -v javac >/dev/null 2>&1 || { echo "javac is not installed"; exit 1; }
JAVA_DIR=$(mktemp -d)
nice -n 10 cargo run -q --offline --locked -j 2 -p ricemath-constants-wasm --example rust_results > "$JAVA_DIR/rust_results.tsv"
javac --release 22 -Xlint:all -Werror -d "$JAVA_DIR/classes" $(find java/src/main/java -name '*.java')
javac --release 22 -Xlint:all -Werror -cp "$JAVA_DIR/classes" -d "$JAVA_DIR/tests" $(find java/src/test/java -name '*.java')
RUST_RESULTS="$JAVA_DIR/rust_results.tsv" java --enable-native-access=ALL-UNNAMED \
    -Dricemath.constants.lib="$PWD/target/debug/libricemath_constants_capi.so" \
    -cp "$JAVA_DIR/classes:$JAVA_DIR/tests" com.ricemath.constants.tests.Main
JAVADOC_OUT=$(javadoc -Xdoclint:all --release 22 -quiet -d "$JAVA_DIR/doc" $(find java/src/main/java -name '*.java') 2>&1) || { echo "$JAVADOC_OUT"; exit 1; }
test -z "$JAVADOC_OUT" || { echo "$JAVADOC_OUT"; echo "javadoc: warning"; exit 1; }
rm -rf "$JAVA_DIR"
step "cargo doc: the whole workspace"
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --workspace --no-deps
step "Made files: user pages, language line, footer, release notes"
python3 -I tools/gen_pages.py --check
step "Kotlin: package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP: package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift: package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic: package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "Made files: check of the pages"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
