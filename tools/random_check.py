"""Draw reproducible C ABI cases, compare number forms, and emit a portable bit table."""

from __future__ import annotations

import argparse
import ast
import contextlib
import csv
import ctypes
import importlib
import importlib.util
import io
import math
import os
import random
import re
import secrets
import struct
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[1]
PREFIX = "rm_constants_"
DEFAULT_COUNT = 200
MAX_REDRAWS = 20
NATIVE_REL_LIMIT = 1e-4
EXACT_REL_LIMIT = 1e-9
EXACT_ABS_LIMIT = 1e-12
UNCERTAINTY_LOW = 1e-6
UNCERTAINTY_HIGH = 1e-2
SMALL_INTEGER_MAX = 1000


class Ratio(ctypes.Structure):
    """An exact ratio at the C boundary."""

    _fields_ = [("numerator", ctypes.c_int64), ("denominator", ctypes.c_int64)]


class Measured(ctypes.Structure):
    """A value and its standard uncertainty at the C boundary."""

    _fields_ = [("value", ctypes.c_double), ("std_dev", ctypes.c_double)]


TYPES = {
    "double": ctypes.c_double, "float": ctypes.c_float,
    "int8_t": ctypes.c_int8, "uint8_t": ctypes.c_uint8,
    "int16_t": ctypes.c_int16, "uint16_t": ctypes.c_uint16,
    "int32_t": ctypes.c_int32, "uint32_t": ctypes.c_uint32,
    "int64_t": ctypes.c_int64, "uint64_t": ctypes.c_uint64,
    "size_t": ctypes.c_size_t,
}
Value = int | float | Ratio | Measured


@dataclass
class Param:
    """A scalar parameter or a numeric output pointer."""

    type: str
    name: str
    pointer: bool = False


@dataclass
class Function:
    """A header export classified for scalar calls."""

    name: str
    inputs: list[Param]
    outputs: list[Param]
    reason: str = ""

    @property
    def base(self) -> str:
        """Return the corresponding plain C name."""
        return re.sub(r"_(f32|u|ratio|i64)$", "", self.name)


@dataclass
class RunOptions:
    """Options shared by all cases in one run."""

    seed: int
    count: int
    root: Path
    table: Path | None = None


@dataclass
class CheckContext:
    """Plain signatures and documented comparison modes for one run."""

    seed: int
    signatures: dict[str, Function]
    metadata: dict[str, dict[str, str]]


def rows(path: Path) -> list[dict[str, str]]:
    """Read a tab-separated repository list, ignoring comments."""
    with path.open(encoding="utf-8") as handle:
        return list(csv.DictReader((s for s in handle if not s.startswith("#")), delimiter="\t"))


def number_structures(text: str) -> None:
    """Recognize ratio and measured layouts by their fields, never by a guessed ABI name."""
    layouts: dict[tuple[tuple[str, ...], ...], type[Ratio | Measured]] = {
        (("int64_t", "numerator"), ("int64_t", "denominator")): Ratio,
        (("int64_t", "num"), ("int64_t", "den")): Ratio,
        (("double", "value"), ("double", "std_dev")): Measured,
        (("double", "value"), ("double", "standard_uncertainty")): Measured,
    }
    for match in re.finditer(r"typedef\s+struct\s+\w*\s*{([^}]+)}\s*(\w+)\s*;", text):
        fields = tuple(tuple(field.strip().split()) for field in match[1].split(";")
                       if field.strip())
        if fields in layouts:
            TYPES[match[2]] = layouts[fields]


def prototypes(text: str) -> list[Function]:
    """Classify every exported prototype, refusing unknown ABI layouts."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    number_structures(text)
    found = []
    for match in re.finditer(r"int32_t\s+rm_constants_(\w+)\s*\((.*?)\)\s*;", text, re.DOTALL):
        inputs, outputs, reason = [], [], ""
        for raw_param in match[2].split(","):
            raw = raw_param.strip()
            if raw in ("", "void") or raw.endswith("*detail"):
                continue
            param = re.fullmatch(r"(\w+)\s*(\*)?\s*(\w+)", raw)
            if param is None or param[1] not in TYPES:
                reason = "text, array, or unsupported structure"
                continue
            item = Param(param[1], param[3], bool(param[2]))
            (outputs if item.pointer else inputs).append(item)
        paired = [p.name for p in outputs] == ["value", "std_dev"]
        if len(outputs) != 1 and not paired:
            reason = reason or "multiple outputs or array call"
        if any(p.name in ("out_len", "buf_len", "count", "needed") for p in inputs + outputs):
            reason = "array or buffer call"
        found.append(Function(match[1], inputs, outputs, reason))
    if not found:
        msg = "C header has no exported prototypes"
        raise ValueError(msg)
    return found


def coverage(functions: list[Function], omitted: list[dict[str, str]]) -> None:
    """Require an explicit reason for each unsupported export and reject stale entries."""
    actual = {f.name for f in functions if f.reason}
    listed = {r["function"] for r in omitted if r["reason"].strip()}
    if actual != listed:
        msg = (
            f"not-drawn.tsv differs from header: missing={sorted(actual - listed)}, "
                         f"stale={sorted(listed - actual)}"
        )
        raise ValueError(msg)


def cell(value: Value, kind: str = "double") -> str:
    """Encode one value without decimal rounding."""
    if isinstance(value, Ratio):
        return f"r:{value.numerator}/{value.denominator}"
    if isinstance(value, Measured):
        return f"u:{cell(value.value)},{cell(value.std_dev)}"
    if kind == "float":
        return "f:" + struct.pack(">f", value).hex()
    if isinstance(value, int):
        return f"i:{value}"
    return "d:" + struct.pack(">d", value).hex()


def nominal(value: Value) -> float | int:
    """Convert a number form to the input of its plain function."""
    if isinstance(value, Ratio):
        return value.numerator / value.denominator
    if isinstance(value, Measured):
        return value.value
    return value


def diagnostic(value: Value) -> str:
    """Show decimal precision and hexadecimal bits together."""
    text = f"{nominal(value):.17g} [{cell(value)}]"
    if isinstance(value, Measured):
        text += f" std_dev={value.std_dev:.17g}"
    return text


def examples(root: Path) -> dict[str, dict[str, str]]:
    """Prefer the joined number-form list, otherwise read each module list."""
    joined = root / "docs/number-forms.tsv"
    paths = [joined] if joined.exists() else sorted((root / "docs/number-forms").glob("*.tsv"))
    return {row["function"]: row for path in paths for row in rows(path)}


def example_values(function: Function, metadata: dict[str, str], root: Path) -> list[Value] | None:
    """Read numeric examples without executing expressions from the documentation."""
    text = metadata.get("example", "")
    if not text:
        spec = root / f"spec/functions/{function.base}.yaml"
        if spec.exists():
            match = re.search(r"^example:\s*(.*)$", spec.read_text(), re.MULTILINE)
            text = match[1] if match else ""
            match = re.search(r"\w+\((.*?)\)", text)
            text = match[1] if match else ""
    if not function.inputs:
        return []
    try:
        value = ast.literal_eval("(" + text + ",)" if "," not in text else "(" + text + ")")
    except (ValueError, SyntaxError):
        return None
    values = list(value) if isinstance(value, tuple) else [value]
    return values if len(values) == len(function.inputs) and all(
        isinstance(x, (int, float)) for x in values) else None


def ranged_value(rule: dict[str, str], rng: random.Random) -> float | int:
    """Draw from an explicit interval or a discrete admissible set."""
    if rule.get("choices"):
        return int(rng.choice(rule["choices"].split(",")))
    low, high = float(rule["low"]), float(rule["high"])
    if rule["kind"] == "integer":
        return rng.randint(int(low), int(high))
    if rule["kind"] == "log":
        return math.exp(rng.uniform(math.log(low), math.log(high)))
    if rule["kind"] == "real":
        return rng.uniform(low, high)
    message = f"unknown range kind: {rule['kind']}"
    raise ValueError(message)


def input_form(value: float, kind: str, rng: random.Random) -> Value:
    """Construct a number form without changing integer selectors."""
    if kind == "float":
        return ctypes.c_float(value).value
    if TYPES[kind] is Ratio:
        denominator = 1 if rng.choice((False, True)) else rng.randint(1, SMALL_INTEGER_MAX)
        return Ratio(rng.randint(-SMALL_INTEGER_MAX, SMALL_INTEGER_MAX), denominator)
    if TYPES[kind] is Measured:
        return Measured(value, abs(value) * rng.uniform(UNCERTAINTY_LOW, UNCERTAINTY_HIGH))
    return value if kind == "double" else int(value)


def draw(function: Function, rng: random.Random, ranges: list[dict[str, str]],
         example: list[Value] | None) -> list[Value] | None:
    """Use explicit ranges before examples; never guess an input domain."""
    values = []
    for index, param in enumerate(function.inputs):
        rules = {r["function"]: r for r in ranges if r["input"] == param.name}
        rule = rules.get(function.name, rules.get(function.base))
        if rule:
            value = ranged_value(rule, rng)
        elif example is not None:
            value = nominal(example[index])
            if param.type in ("double", "float") or TYPES[param.type] is Measured:
                value *= math.exp(rng.uniform(math.log(1 / 4), math.log(4)))
        else:
            return None
        values.append(input_form(value, param.type, rng))
    return values


class Library:
    """A C library invoked only through signatures parsed from its header."""

    def __init__(self, path: Path) -> None:
        """Load the selected shared library; missing files are fatal."""
        self.dll = ctypes.CDLL(str(path.resolve()))

    def call(self, function: Function, inputs: list[Value]) -> tuple[int, Value]:
        """Return the status and a numeric result, pairing uncertainty outputs."""
        export = getattr(self.dll, PREFIX + function.name)
        export.argtypes = [TYPES[p.type] for p in function.inputs] + [
            ctypes.POINTER(TYPES[p.type]) for p in function.outputs] + [ctypes.c_void_p]
        export.restype = ctypes.c_int32
        outputs = [TYPES[p.type]() for p in function.outputs]
        status = export(*inputs, *(ctypes.byref(out) for out in outputs), None)
        if len(outputs) == 2:
            return status, Measured(outputs[0].value, outputs[1].value)
        output = outputs[0]
        return status, output if isinstance(output, (Ratio, Measured)) else output.value


def difference(actual: Value, expected: Value, form: str, mode: str) -> tuple[bool, float, float]:
    """Apply the task's limits, preserving exact bit comparisons where required."""
    a, b = nominal(actual), nominal(expected)
    limit = 0.0
    if form == "f32":
        b = ctypes.c_float(b).value
        if mode == "native":
            limit = NATIVE_REL_LIMIT * abs(b)
        else:
            good = cell(float(a), "float") == cell(float(b), "float")
            if isinstance(actual, Measured) and isinstance(expected, Measured):
                good = (good and math.isfinite(actual.std_dev) and actual.std_dev >= 0
                        and cell(actual.std_dev, "float") == cell(expected.std_dev, "float"))
            return good, a - b, limit
    if form in ("ratio", "i64") and mode == "exact":
        limit = max(EXACT_ABS_LIMIT, EXACT_REL_LIMIT * abs(b))
    if limit:
        good = math.isfinite(a) and math.isfinite(b) and abs(a - b) <= limit
    else:
        good = cell(float(a)) == cell(float(b))
    if isinstance(actual, Measured):
        good = good and math.isfinite(actual.std_dev) and actual.std_dev >= 0
    return good, a - b, limit


def failure(seed: int, function: Function, inputs: list[Value],
            comparison: tuple[Value, Value, float, float]) -> None:
    """Print all information needed to reproduce a failed comparison."""
    actual, expected, delta, limit = comparison
    presented = ", ".join(diagnostic(value) + " " + cell(value, param.type)
                          for value, param in zip(inputs, function.inputs, strict=True))
    print(f"failure: seed {seed}; function {function.name}; inputs "
          f"{presented}; "
          f"actual {diagnostic(actual)}; "
          f"expected {diagnostic(expected)}; difference {delta:.17g}; limit {limit:.17g}")


def sample(library: Library | StandIn, function: Function, rng: random.Random,
           ranges: list[dict[str, str]], example: list[Value] | None,
           ) -> tuple[int, list[Value], Value]:
    """Allow at most twenty redraws after the first rejected draw."""
    remaining = MAX_REDRAWS
    while True:
        inputs = draw(function, rng, ranges, example)
        assert inputs is not None
        status, result = library.call(function, inputs)
        if 0 in (status, remaining):
            return status, inputs, result
        remaining -= 1


def compare_form(library: Library | StandIn, function: Function, inputs: list[Value],
                 result: Value, context: CheckContext) -> int:
    """Compare a form with a separately called plain function at identical nominal inputs."""
    if function.base == function.name:
        return 0
    plain = context.signatures.get(function.base)
    if plain is None or plain.reason:
        message = f"missing plain signature for {function.name}"
        raise ValueError(message)
    plain_inputs: list[Value] = [nominal(value) for value in inputs]
    status, expected = library.call(plain, plain_inputs)
    form = function.name.rsplit("_", 1)[1]
    column = {"i64": "integer", "u": "uncertain"}.get(form, form)
    mode = context.metadata.get(function.base, {}).get(column, "rounded")
    good, delta, limit = difference(result, expected, form, mode)
    if status or not good:
        failure(context.seed, function, inputs, (result, expected, delta, limit))
        return 1
    return 0


def run(library: Library | StandIn, functions: list[Function], options: RunOptions) -> int:
    """Generate cases, retry domain errors, compare forms, and return an exit status."""
    seed, count, root, table = options.seed, options.count, options.root, options.table
    print(f"random check: seed {seed}")
    rng = random.Random(seed)
    metadata = examples(root)
    ranges = [r for path in sorted((root / "tools/random_inputs.d").glob("ranges*.tsv"))
              for r in rows(path)]
    findings = {r["function"] for r in rows(root / "tools/random_inputs.d/findings.tsv")}
    print(f"open findings: {len(findings)}")
    context = CheckContext(seed, {f.name: f for f in functions}, metadata)
    failures = cases = drawn = 0
    missing = []
    with contextlib.ExitStack() as stack:
        handle = (stack.enter_context(table.open("w", encoding="ascii", newline="\n"))
                  if table else None)
        if handle:
            handle.write(f"# seed {seed}\n")
        for function in functions:
            if function.reason or function.name in findings or function.base in findings:
                continue
            meta = metadata.get(function.base, {})
            example = example_values(function, meta, root)
            if draw(function, rng, ranges, example) is None:
                missing.append(function.name)
                continue
            drawn += 1
            for _case in range(count):
                status, inputs, result = sample(library, function, rng, ranges, example)
                if status:
                    failures += 1
                    failure(seed, function, inputs, (float(status), 0, float(status), 0))
                    continue
                cases += 1
                if handle:
                    cells = [cell(v, p.type) for v, p in zip(inputs, function.inputs, strict=True)]
                    kind = function.outputs[0].type
                    handle.write("\t".join([function.name, *cells, cell(result, kind)]) + "\n")
                failures += compare_form(library, function, inputs, result, context)
        print(f"no inputs: {len(missing)}" + (": " + ", ".join(missing) if missing else ""))
        if cases == 0:
            failures += 1
            print("failure: table has no case")
    if failures:
        print(f"random check: {failures} failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1
    print(f"random check: {cases} cases, {drawn} functions, 0 failures")
    return 0


@dataclass
class RefLine:
    """One reference line: a callable of a program and the limit of its stored-table test."""

    function: str
    args: list[str]
    call: Callable[..., object]
    rel: float
    absolute: float | Callable[..., float]


def load_references(root: Path) -> tuple[dict[str, list[RefLine]], dict[str, str]]:
    """Read tools/random_reference.d/*.tsv; programs are imported as modules, never run."""
    lines: dict[str, list[RefLine]] = {}
    none: dict[str, str] = {}
    modules: dict[str, object] = {}
    for path in sorted((root / "tools/random_reference.d").glob("*.tsv")):
        for row in rows(path):
            name = row["function"]
            if row["program"] == "none":
                none[name] = row["source"]
                continue
            if row["program"] not in modules:
                spec = importlib.util.spec_from_file_location(
                    Path(row["program"]).stem, root / row["program"])
                if spec is None or spec.loader is None:
                    raise ImportError(row["program"])
                module = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                modules[row["program"]] = module
            module = modules[row["program"]]
            absolute = row["abs"]
            limit: float | Callable[..., float] = (
                float(absolute) if absolute[:1].isdigit() else getattr(module, absolute))
            lines.setdefault(name, []).append(RefLine(
                name, row["args"].split(","), getattr(module, row["callable"]),
                float(row["rel"]), limit))
    return lines, none


def reference_args(line: RefLine, function: Function, inputs: list[Value],
                   keys: list[str]) -> list[object]:
    """Build the arguments: an input name, `key:NAME` (row key of a constant index), `@function`."""
    named = {p.name: nominal(v) for p, v in zip(function.inputs, inputs, strict=True)}
    out: list[object] = []
    for item in line.args:
        if item == "@function":
            out.append(function.name)
        elif item.startswith("key:"):
            out.append(keys[int(named[item[4:]])])
        elif item:
            out.append(named[item])
    return out


def reference_result(lines: list[RefLine], function: Function, inputs: list[Value],
                     keys: list[str]) -> tuple[Any, float, float] | None:
    """Return the first reference that has a result: (result, relative limit, absolute limit)."""
    for line in lines:
        args = reference_args(line, function, inputs, keys)
        result = line.call(*args)
        if result is not None:
            absolute = line.absolute(*args) if callable(line.absolute) else line.absolute
            return result, line.rel, absolute
    return None


def reference_failure(seed: int, function: Function, inputs: list[Value], actual: Value,
                      found: tuple[tuple[Any, float, float], object]) -> None:
    """Print the seed, the function, the inputs, both results, the difference and the limit."""
    presented = ", ".join(diagnostic(v) for v in inputs)
    (expected, rel, absolute), delta = found
    print(f"failure: seed {seed}; function {function.name}; inputs {presented}; "
          f"rust {diagnostic(actual)}; reference {expected}; "
          f"difference {delta}; limit relative {rel} absolute {absolute}")


def reference_within(actual: Value, result: tuple[Any, float, float]) -> tuple[bool, object]:
    """Compare a value, or a value and its uncertainty, with the reference and its limit."""
    expected, rel, absolute = result
    got = [actual.value, actual.std_dev] if isinstance(actual, Measured) else [actual]
    want = list(expected) if isinstance(expected, tuple) else [expected]
    worst: Any = 0
    good = len(got) == len(want)
    for a, b in zip(got, want, strict=False):
        delta = abs(b - a)
        limit = max(rel * abs(b), absolute)
        good = good and math.isfinite(float(a)) and delta <= limit
        worst = max(worst, delta)
    return good, worst


def compare_cases(library: Library | StandIn, function: Function, lines: list[RefLine],
                  keys: list[str], state: tuple[Any, ...]) -> tuple[int, int, int]:
    """Run the cases of one function; return (failures, compared, without reference value)."""
    seed, count, rng, ranges, example = state
    failures = cases = skipped = 0
    for _case in range(count):
        status, inputs, actual = sample(library, function, rng, ranges, example)
        if status:
            failures += 1
            failure(seed, function, inputs, (float(status), 0, float(status), 0))
            continue
        result = reference_result(lines, function, inputs, keys)
        if result is None:
            skipped += 1
            continue
        cases += 1
        good, delta = reference_within(actual, result)
        if not good:
            failures += 1
            reference_failure(seed, function, inputs, actual, (result, delta))
    return failures, cases, skipped


def run_reference(library: Library | StandIn, functions: list[Function], options: RunOptions,
                  references: tuple[dict[str, list[RefLine]], dict[str, str]],
                  *, complete: bool = False) -> int:
    """Draw new inputs for each function with a reference line and compare; return a status."""
    seed, count, root = options.seed, options.count, options.root
    print(f"random check: seed {seed}")
    rng = random.Random(seed)
    metadata = examples(root)
    ranges = [r for path in sorted((root / "tools/random_inputs.d").glob("ranges*.tsv"))
              for r in rows(path)]
    findings = {r["function"] for r in rows(root / "tools/random_inputs.d/findings.tsv")}
    lines, none = references
    constants = root / "spec/constants.tsv"
    keys = [r["key"] for r in rows(constants)] if constants.exists() else []
    failures = cases = drawn = skipped = 0
    no_line, with_reference, with_none = [], set(), set()
    for function in functions:
        if function.reason or function.name in findings or function.base in findings:
            continue
        example = example_values(function, metadata.get(function.base, {}), root)
        if draw(function, rng, ranges, example) is None or function.name != function.base:
            continue
        state = (seed, count, rng, ranges, example)
        if function.name in lines:
            with_reference.add(function.name)
        elif function.name in none:
            with_none.add(function.name)
            continue
        else:
            no_line.append(function.name)
            continue
        drawn += 1
        bad, done, skip = compare_cases(library, function, lines[function.name], keys, state)
        failures += bad
        cases += done
        skipped += skip
    print(f"reference: {len(with_reference)} functions, none: {len(with_none)}, "
          f"no line: {len(no_line)}, open findings: {len(findings)}")
    if no_line:
        print("no line: " + ", ".join(no_line))
        failures += complete
    print(f"cases with no reference value: {skipped}")
    if cases == 0:
        failures += 1
        print("failure: no case was compared")
    if failures:
        print(f"random check: {failures} failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1
    print(f"random check: {cases} cases, {drawn} functions, 0 failures")
    return 0


def check_mpmath() -> bool:
    """Require mpmath 1.3.0 for the reference mode; a missing tool is a failure, never a skip."""
    try:
        mpmath = importlib.import_module("mpmath")
    except ImportError:
        mpmath = None
    if mpmath is None or mpmath.__version__ != "1.3.0":
        print("MISSING TOOL: mpmath (version 1.3.0)")
        return False
    return True


class StandIn:
    """Deterministic scalar ABI stand-in used only by the executable self-test."""

    def __init__(self, *, wrong: bool = False, rejects: int = 0) -> None:
        """Configure deliberate rejection or a faulty float form."""
        self.wrong = wrong
        self.rejects = rejects
        self.calls = 0

    def call(self, function: Function, inputs: list[Value]) -> tuple[int, Value]:
        """Return a rounded identity, optionally corrupted or rejected."""
        self.calls += 1
        if self.calls <= self.rejects:
            return 1, 0.0
        value = float(nominal(inputs[0]))
        if function.name.endswith("_f32"):
            return 0, ctypes.c_float(value + int(self.wrong)).value
        return 0, value


def choose_seed() -> int:
    """Use the explicit seed when present, otherwise obtain fresh system randomness."""
    seed = os.environ.get("RICEMATH_RANDOM_SEED")
    return secrets.randbits(63) if seed is None else int(seed)


def self_test_layouts(root: Path, functions: list[Function]) -> None:
    """Check coverage, missing libraries, and portable cells."""
    coverage(functions, [])
    try:
        coverage(prototypes("int32_t rm_constants_text(char *out);"), [])
    except ValueError:
        pass
    else:
        msg = "missing header exclusion was accepted"
        raise AssertionError(msg)
    try:
        Library(root / "missing-library.so")
    except OSError:
        pass
    else:
        msg = "missing C library was accepted"
        raise AssertionError(msg)
    ratio = Ratio(1, 2)
    measured = Measured(1, 0)
    assert cell(ratio) == "r:1/2"
    assert nominal(ratio) == ratio.numerator / ratio.denominator
    assert cell(measured).startswith("u:d:")
    assert cell(1) == "i:1"
    assert len(cell(1.0)) == 18
    assert len(cell(1.0, "float")) == 10
    assert struct.unpack(">d", bytes.fromhex(cell(measured.value)[2:]))[0] == measured.value
    assert difference(measured, measured.value, "u", "rounded")[0]
    assert not difference(Measured(1, -1), 1.0, "u", "rounded")[0]
    assert not difference(Measured(1, math.inf), 1.0, "u", "rounded")[0]
    assert difference(ratio, nominal(ratio), "ratio", "exact")[0]
    assert not difference(ratio, 1.0, "ratio", "exact")[0]
    assert difference(1.0, 1.0, "f32", "native")[0]
    assert not difference(2.0, 1.0, "f32", "native")[0]
    assert not difference(-0.0, 0.0, "u", "rounded")[0]


def self_test_reference(root: Path, functions: list[Function]) -> None:
    """Prove a right reference passes and a wrong one exits 1 with the facts and repeat line."""
    seed = secrets.randbits(63)

    def right(x: float) -> float:
        return x

    def wrong(x: float) -> float:
        return x + 1.0

    def status(call: Callable[..., object]) -> tuple[int, str]:
        line = RefLine("probe", ["x"], call, 1e-12, 0.0)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = run_reference(StandIn(), functions, RunOptions(seed, 2, root),
                                 ({"probe": [line]}, {}))
        return code, output.getvalue()

    assert status(right)[0] == 0
    code, text = status(wrong)
    assert code == 1
    for word in (f"seed {seed}", "function probe", "inputs", "rust", "reference", "difference",
                 "limit", f"repeat with RICEMATH_RANDOM_SEED={seed}"):
        assert word in text
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        assert run_reference(StandIn(), functions, RunOptions(seed, 2, root), ({}, {}),
                             complete=True) == 1
    assert "no line: 1" in output.getvalue()


def self_test(*, fault: bool = False) -> int:
    """Prove seed, retry, failure, coverage, and bit-table contracts using a stand-in."""
    functions = prototypes("int32_t rm_constants_probe(double x, double *out, "
                           "rm_constants_detail *detail); int32_t rm_constants_probe_f32("
                           "float x, float *out, rm_constants_detail *detail);")
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        lists = root / "tools/random_inputs.d"
        lists.mkdir(parents=True)
        (root / "docs/number-forms").mkdir(parents=True)
        (lists / "ranges.tsv").write_text("function\tinput\tlow\thigh\tkind\n"
                                         "probe\tx\t0.25\t4\treal\n")
        (lists / "findings.tsv").write_text("function\tseed\tinputs\tactual\texpected\n")
        table = root / "cases.tsv"
        outputs = []
        seeds = [choose_seed() if fault else secrets.randbits(63), secrets.randbits(63)]
        assert seeds[0] != seeds[1]
        for seed in (*seeds, seeds[0]):
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                assert run(StandIn(), functions, RunOptions(seed, 3, root, table)) == 0
            outputs.append((output.getvalue(), table.read_bytes()))
            assert output.getvalue().splitlines()[0] == f"random check: seed {seed}"
        assert outputs[0] != outputs[1]
        assert outputs[0] == outputs[2]
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            assert run(StandIn(wrong=True), functions, RunOptions(seeds[0], 1, root)) == 1
        if fault:
            print(output.getvalue(), end="")
            return 1
        for word in ("probe_f32", "inputs", "actual", "expected", "difference", "limit",
                     f"repeat with RICEMATH_RANDOM_SEED={seeds[0]}"):
            assert word in output.getvalue()
        with contextlib.redirect_stdout(io.StringIO()):
            assert run(StandIn(rejects=MAX_REDRAWS), functions, RunOptions(seeds[0], 1, root)) == 0
            rejected = StandIn(rejects=1000)
            assert run(rejected, functions[:1], RunOptions(seeds[0], 1, root)) == 1
            assert rejected.calls == MAX_REDRAWS + 1
            assert run(StandIn(), [], RunOptions(seeds[0], 1, root)) == 1
        self_test_layouts(root, functions)
        self_test_reference(root, functions[:1])
    print("random check self-test: fresh seeds, repeatable, wrong result, retries, "
          "missing dependencies, header coverage, table cells, wrong reference: ok")
    return 0


def main() -> int:
    """Run the standalone checker against the C library built by the gate."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=DEFAULT_COUNT)
    parser.add_argument("--table", type=Path)
    parser.add_argument("--library", type=Path,
                        default=ROOT / "target/debug/libricemath_constants_capi.so")
    parser.add_argument("--reference", action="store_true",
                        help="compare with the independent mpmath references")
    parser.add_argument("--complete", action="store_true",
                        help="with --reference: a drawn function with no line fails")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--self-test-fault", action="store_true", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.self_test or args.self_test_fault:
        return self_test(fault=args.self_test_fault)
    if args.count < 1:
        parser.error("--count must be positive")
    if args.reference and not check_mpmath():
        return 1
    seed = choose_seed()
    try:
        functions = prototypes((ROOT / "capi/include/ricemath_constants.h").read_text())
        coverage(functions, rows(ROOT / "tools/random_inputs.d/not-drawn.tsv"))
        if args.reference:
            return run_reference(Library(args.library), functions,
                                 RunOptions(seed, args.count, ROOT),
                                 load_references(ROOT), complete=args.complete)
        return run(Library(args.library), functions, RunOptions(seed, args.count, ROOT, args.table))
    except (OSError, ValueError, AttributeError, OverflowError) as error:
        print(f"random check: seed {seed}")
        print(f"failure: {error}")
        print(f"random check: 1 failures; repeat with RICEMATH_RANDOM_SEED={seed}")
        return 1


if __name__ == "__main__":
    sys.exit(main())
