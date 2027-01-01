"""Check native Blood source restrictions and live test summaries, without compiler calls."""

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MATH = [
    "exp",
    "exp2",
    "expm1",
    "ln",
    "log1p",
    "log2",
    "log10",
    "pow",
    "sin",
    "cos",
    "sin_cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sinh",
    "cosh",
    "tanh",
    "cbrt",
    "hypot",
    "erf",
    "erfc",
]
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|//[^\n]*|/\*.*?\*/', re.DOTALL)


def code(text: str, *, strings: bool = False) -> str:
    """Remove comments, and optionally strings, while retaining line boundaries."""

    def replace(match: re.Match[str]) -> str:
        token = match[0]
        if token.startswith('"') and not strings:
            return token
        return re.sub(r"[^\n]", " ", token)

    return TOKEN.sub(replace, text)


def restrictions(root: Path) -> list[str]:
    """Return file-specific failures for the pinned, dependency-free native package."""
    errors = []

    def require(path: Path, valid: object, reason: str) -> None:
        if not valid:
            errors.append(f"{path.relative_to(root)}: {reason}")

    workspace = root / "blood/workspace.blood"
    text = code(workspace.read_text(encoding="utf-8"))
    require(
        workspace,
        re.sub(r"\s+", "", text)
        == 'Workspace{members:["constants","check","example","bench"],toolchain:"0.0.25"}',
        "expected constants/check/example/bench members and toolchain 0.0.25",
    )
    library = root / "blood/constants/package.blood"
    text = code(library.read_text(encoding="utf-8"))
    version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    require(
        library,
        bool(re.search(r'\bname\s*:\s*"ricemath_constants"', text)),
        "expected library name ricemath_constants",
    )
    require(
        library,
        bool(re.search(r'\bversion\s*:\s*"' + re.escape(version) + '"', text)),
        "library version differs from Cargo.toml",
    )
    require(library, bool(re.search(r"\bcaps\s*:\s*\[\s*\]", text)), "expected caps: []")
    require(
        library,
        not re.search(r"\b(?:deps|test_deps)\b", code(text, strings=True)),
        "library must have no deps or test_deps",
    )
    checker = root / "blood/check/package.blood"
    text = code(checker.read_text(encoding="utf-8"))
    require(
        checker,
        re.sub(r"\s+", "", text)
        == 'Package{name:"check"version:"' + version
        + '"entry:"check.main"deps:[Dep{name:"ricemath_constants"}]caps:[.Env,.Fs,.Stdio]}',
        "checker must depend only on the native Blood constants package",
    )
    example = root / "blood/example/package.blood"
    text = code(example.read_text(encoding="utf-8"))
    require(
        example,
        re.sub(r"\s+", "", text)
        == 'Package{name:"example"version:"' + version
        + '"entry:"example.main"deps:[Dep{name:"ricemath_constants"}]caps:[.Stdio]}',
        "example must depend only on the native Blood constants package",
    )
    bench = root / "blood/bench/package.blood"
    text = code(bench.read_text(encoding="utf-8"))
    require(
        bench,
        re.sub(r"\s+", "", text)
        == 'Package{name:"bench"version:"0.1.0"deps:[Dep{name:"ricemath_constants"}]caps:[]}',
        "bench must depend only on the native Blood constants package and have no caps",
    )
    errors += missing_names(root)
    gate = root / "tools/gate.d/75-blood.sh"
    text = "\n".join(line for line in gate.read_text(encoding="utf-8").splitlines()
                     if not line.lstrip().startswith("#"))
    require(
        gate,
        not re.search(r"\b(?:cc|gcc|clang|rustc|cargo\s+(?:build|rustc))\b", text)
        and not re.search(r"\b(?:LD_LIBRARY_PATH|DYLD_LIBRARY_PATH|LIBRARY_PATH)\s*=", text),
        "Blood step must build no native library and set no library path",
    )
    for path in sorted((root / "blood").rglob("*.blood")):
        if ".blood" in path.relative_to(root / "blood").parts:
            continue
        text = code(path.read_text(encoding="utf-8"), strings=True)
        require(path, not re.search(r"\bextern\b", text), "extern is forbidden")
        if path.name == "package.blood":
            require(path, not re.search(r"\bffi\b", text), "ffi is forbidden")
        if path.is_relative_to(root / "blood/constants"):
            if not path.name.endswith(("_tests.blood", "_test.blood")):
                require(
                    path,
                    not re.search(r"\bstd\s*\.\s*sys\s*\.", text),
                    "std.sys. is forbidden outside tests",
                )
            call = re.search(r"\b(" + "|".join(MATH) + r")\s*\(", text)
            require(path, call is None, f"prohibited math call: {call[1] if call else ''}")
    errors += named_group(root)
    return errors


def named_group(root: Path) -> list[str]:
    """Return failures of the named group against src/named.rs and its replay list."""
    errors = []

    def require(path: Path, valid: object, reason: str) -> None:
        if not valid:
            errors.append(f"{path.relative_to(root)}: {reason}")

    # Source declaration order defines the group: measured getters count separately.
    rust = (root / "src/named.rs").read_text(encoding="utf-8")
    declarations = re.findall(r"^pub (?:const )?fn (\w+)\(", rust, re.MULTILINE)
    generated = (root / "src/generated/named.rs").read_text(encoding="utf-8")
    twins = [name + "_f32" for name in declarations
             if re.search(r"pub fn " + name + r"_f32\(", generated)]
    required = set(declarations + twins)
    named = root / "blood/constants/named.blood"
    text = named.read_text(encoding="utf-8")
    exports = re.findall(r"^pub fn (\w+)\s*\(", code(text), re.MULTILINE)
    omitted = set(re.findall(r"^// Not ported: (\w+): .+", text, re.MULTILINE))
    require(named, len(exports) == len(set(exports)), "duplicate named export")
    require(named, set(exports).isdisjoint(omitted), "export is also marked not ported")
    require(
        named, set(exports) | omitted == required, "named group differs from all 40 declarations"
    )
    replay = root / "blood/check/named.blood"
    text = code(replay.read_text(encoding="utf-8"))
    inventory = re.search(r"NAMED_FUNCTIONS: \[str; \d+\] = \[(.*?)\]", text, re.DOTALL)
    names = re.findall(r'"(\w+)"', inventory[1]) if inventory else []
    require(replay, len(names) == len(set(names)), "duplicate named replay export")
    require(
        replay, set(names) == set(exports), "named export has no replay inventory or vice versa"
    )
    return errors


def missing_names(root: Path) -> list[str]:
    """Return a failure for each public function of src/ missing from blood/ and the page."""
    page = root / "blood/README.md"
    line = re.search(r"^Not in this language:(.*)$", page.read_text(encoding="utf-8"), re.MULTILINE)
    if line is None:
        return [f"{page.relative_to(root)}: missing the line `Not in this language:`"]
    listed = set(re.findall(r"`(\w+)`", line[1]))
    endings = tuple(e for e in listed if e.startswith("_"))
    rust = set()
    for path in (*(root / "src").glob("*.rs"), *(root / "src/generated").glob("*.rs")):
        body = path.read_text(encoding="utf-8")
        rust |= set(re.findall(r"^pub (?:const )?fn (\w+)\(", body, re.MULTILINE))
    have, ported = set(), set()
    for path in (root / "blood/constants").glob("*.blood"):
        text = path.read_text(encoding="utf-8")
        ported |= set(re.findall(r"^// Not ported: (\w+): .+", text, re.MULTILINE))
        if not path.name.endswith(("_tests.blood", "_test.blood")):
            have |= set(re.findall(r"^pub fn (\w+)\s*\(", code(text), re.MULTILINE))
    out = [f"blood/README.md: `Not in this language:` lacks the not-ported name {n}"
           for n in sorted(ported - listed)]
    out += [
        f"blood/README.md: public function of src/ is not in blood/constants/ and not on the "
        f"`Not in this language:` line: {name}"
        for name in sorted(rust - have - listed - ported)
        if not name.endswith(endings)
    ]
    return out


def page_example(root: Path, binary: Path) -> list[str]:
    """Return failures when the page example differs from blood/example/ or from its output."""
    text = (root / "blood/README.md").read_text(encoding="utf-8")
    section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
    code_block = re.search(r"```blood\n(.*?)```", section, re.DOTALL)
    output = re.search(r"The output:\n\n```text\n(.*?)```", section, re.DOTALL)
    if code_block is None or output is None:
        return ["blood/README.md: the example section needs a code block and its output"]
    out = []
    source = (root / "blood/example/main.blood").read_text(encoding="utf-8")
    if code_block[1] != source:
        out.append("blood/README.md: the example code differs from blood/example/main.blood")
    run = subprocess.run(
        ["/bin/sh", "-c", 'exec "$EXAMPLE_BIN"'],
        env={"EXAMPLE_BIN": str(binary), "PATH": "/usr/bin:/bin"},
        capture_output=True, text=True, check=False, timeout=60,
    )
    if run.returncode != 0 or run.stdout != output[1]:
        out.append("blood/README.md: the output of blood/example/ differs from the page")
    return out


def test_count(root: Path) -> int:
    """Count declared tests in the source tree, excluding compiler stores."""
    return sum(
        len(re.findall(r'^\s*test\s+"', code(p.read_text(encoding="utf-8")), re.MULTILINE))
        for p in (root / "blood").rglob("*.blood")
        if ".blood" not in p.relative_to(root / "blood").parts
    )


def counts(text: str, expected: int) -> bool:
    """Accept one live, complete execution summary and no cached execution."""
    summaries = re.findall(
        r"\bpicked=(\d+) executed=(\d+) passed=(\d+) "
        r"failed=(\d+) skipped=(\d+) refused=(\d+)\b",
        text,
    )
    cached = re.search(r"\bcached\b", text, re.IGNORECASE)
    return (
        expected > 0
        and not cached
        and len(summaries) == 1
        and tuple(map(int, summaries[0])) == (expected, expected, expected, 0, 0, 0)
    )


def self_test() -> None:
    """Exercise isolated source violations, comment handling and refusal summaries."""
    parent = ROOT / "target/blood"
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="restrictions-", dir=parent) as directory:
        root = Path(directory)
        shutil.copytree(ROOT / "blood", root / "blood", ignore=shutil.ignore_patterns(".blood"))
        shutil.copyfile(ROOT / "Cargo.toml", root / "Cargo.toml")
        (root / "src/generated").mkdir(parents=True)
        for source in (ROOT / "src").glob("*.rs"):
            shutil.copyfile(source, root / "src" / source.name)
        for source in (ROOT / "src/generated").glob("*.rs"):
            shutil.copyfile(source, root / "src/generated" / source.name)
        (root / "tools/gate.d").mkdir(parents=True)
        gate = Path("tools/gate.d/75-blood.sh")
        shutil.copyfile(ROOT / gate, root / gate)
        assert not restrictions(root), restrictions(root)
        page = root / "blood/README.md"
        original = page.read_text(encoding="utf-8")
        page.write_text(original.replace("`value_batch`, ", ""), encoding="utf-8")
        assert any("value_batch" in e for e in restrictions(root))
        page.write_text(original, encoding="utf-8")
        cases = [
            ("workspace.blood", 'toolchain: "0.0.25"', ""),
            ("constants/package.blood", 'version: "0.1.0"', 'version: "wrong"'),
            ("constants/package.blood", "caps: []", "caps: [.Fs]"),
            ("constants/package.blood", "caps: []", ""),
            ("constants/package.blood", "caps: []", "caps: [], deps: []"),
            ("constants/package.blood", "caps: []", "caps: [], test_deps: []"),
            ("check/package.blood", "Package {", "Package { ffi: []"),
            ("check/package.blood", 'name: "ricemath_constants"', 'name: "native_library"'),
            ("constants/lib.blood", "", "\nextern fn bad()\n"),
            ("constants/lib.blood", "", "\nstd.sys.Fs.read()\n"),
        ]
        cases += [("constants/lib.blood", "", f"\nstd.f64.{name} (0.0)\n") for name in MATH]
        cases += [
            ("constants/named.blood", "pub fn speed_of_light()", "pub fn unknown()"),
            ("constants/named.blood", "", "\npub fn extra() -> f64 { 0.0 }\n"),
            ("check/named.blood", '"speed_of_light",', '"unknown",'),
        ]
        for name, old, new in cases:
            path = root / "blood" / name
            original = path.read_text(encoding="utf-8")
            path.write_text(
                original.replace(old, new, 1) if old else original + new, encoding="utf-8"
            )
            errors = restrictions(root)
            assert errors
            assert any(str(path.relative_to(root)) in e for e in errors), (name, new)
            path.write_text(original, encoding="utf-8")
        path = root / gate
        original = path.read_text(encoding="utf-8")
        for added in ("cargo build -p ricemath-constants-capi", "cc bridge.c -lconstants",
                      "LD_LIBRARY_PATH=target/debug blood test",
                      "DYLD_LIBRARY_PATH=target/debug blood test"):
            path.write_text(original + "\n" + added + "\n", encoding="utf-8")
            assert any(str(gate) in error for error in restrictions(root)), added
        path.write_text(original, encoding="utf-8")
        path = root / "blood/constants/lib.blood"
        with path.open("a", encoding="utf-8") as stream:
            stream.write(
                "\n// extern fn bad; std.sys.Fs; std.f64.exp(1)\n"
                "/* extern fn bad; std.sys.Fs; std.f64.exp(1) */\n"
            )
        assert not restrictions(root), restrictions(root)
    # Exercise the actual gate preflight with a PATH that cannot contain Blood.
    gate = (ROOT / "tools/gate.d/75-blood.sh").read_text(encoding="utf-8")
    preflight = gate.split("python3 -I tools/blood_gate.py", 1)[0]
    missing = subprocess.run(
        ["/bin/sh", "-s"], input="step() { :; }; " + preflight,
        env={"PATH": "/nonexistent"}, capture_output=True, text=True, check=False, timeout=5,
    )
    assert missing.returncode != 0
    assert "blood" in missing.stdout
    assert not re.search(r"\b(?:skip|pass)\b", missing.stdout, re.IGNORECASE)
    n = test_count(ROOT)
    summary = f"picked={n} executed={n} passed={n} failed=0 skipped=0 refused=0"
    assert counts(summary, n)
    assert not counts(summary, 0)
    for bad in (
        "",
        summary + " cached=0",
        summary + "\n" + summary,
        summary.replace(f"executed={n}", "executed=0"),
        summary.replace(f"picked={n}", "picked=0"),
        summary.replace(f"passed={n}", "passed=0"),
        summary.replace("failed=0", "failed=1"),
        summary.replace("skipped=0", "skipped=1"),
        summary.replace("refused=0", "refused=1"),
    ):
        assert not counts(bad, n), bad
    print("Blood gate self-test: ok")


def main() -> None:
    """Read sources or a live compiler stream; never read stored execution output."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--counts", action="store_true")
    parser.add_argument("--example", type=Path, help="built example program to run")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    elif args.example:
        errors = page_example(ROOT, args.example)
        if errors:
            raise SystemExit("\n".join(errors))
        print("Blood example: code and output equal the page")
    elif args.counts:
        if not counts(sys.stdin.read(), test_count(ROOT)):
            message = "ERROR: Blood test counts missing, cached or inconsistent with sources"
            raise SystemExit(message)
        print(f"Blood live tests: {test_count(ROOT)} picked, executed and passed")
    else:
        errors = restrictions(ROOT)
        if errors:
            raise SystemExit("\n".join(errors))
        print("Blood native source restrictions: ok")


if __name__ == "__main__":
    main()
