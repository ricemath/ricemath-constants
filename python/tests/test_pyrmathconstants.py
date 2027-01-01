"""Tests of pyrmathconstants: coverage of the Rust API, fixture replay, errors, threads.

Environment: PYRMATHCONSTANTS_LIB (the C library) and RUST_RESULTS (the file that
`cargo run -p ricemath-constants-wasm --example rust_results` prints). tools/gate.sh sets both.
"""

import csv
import inspect
import os
import re
import struct
import unittest
from collections.abc import Callable
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pyrmathconstants as rm

ROOT = Path(__file__).resolve().parents[2]


def bits(v: float) -> str:
    return struct.pack(">d", v).hex()


def rust_public_functions() -> dict[str, list[str]]:
    """Public functions of the crate (src/*.rs, top level) with their argument names."""
    found: dict[str, list[str]] = {}
    for path in (ROOT / "src").glob("*.rs"):
        if path.name in ("uncertain.rs", "error.rs", "table_2022.rs"):
            continue
        for m in re.finditer(
            r"^pub (?:const )?fn (\w+)(?:<[^>]*>)?\(([^)]*)\)", path.read_text(), re.MULTILINE
        ):
            args = [a.split(":")[0].strip() for a in m.group(2).split(",") if a.strip()]
            found[m.group(1)] = args
    return found


def missing_c_bindings(header: str, source: str, page: str) -> set[str]:
    """Require each C binding except float forms with a documented omission."""
    documented = any(
        len(cells := [cell.strip() for cell in row.split("|")]) == 5
        and cells[1:3] == ["python", "`*_f32`"]
        and bool(cells[3])
        for row in page.splitlines()
    )
    names = set(re.findall(r"\b(rm_constants_\w+)\(", header))
    return {
        name
        for name in names
        if f'"{name}"' not in source
        and not (documented and name.endswith("_f32") and name[:-4] in names)
    }


class TestCoverage(unittest.TestCase):
    def test_every_rust_function_has_a_typed_documented_python_function(self) -> None:
        funcs = rust_public_functions()
        self.assertGreaterEqual(len(funcs), 50)
        for fn, args in funcs.items():
            with self.subTest(fn=fn):
                py = getattr(rm, fn)
                self.assertTrue(inspect.getdoc(py), "docstring")
                self.assertIn("Example", inspect.getdoc(py) or "")
                sig = inspect.signature(py)
                self.assertNotEqual(sig.return_annotation, inspect.Signature.empty)
                for p in sig.parameters.values():
                    self.assertNotEqual(p.annotation, inspect.Parameter.empty)
                # Batch outputs are caller-owned; scalar outputs remain Python return values.
                want = args if fn.endswith("_batch") else [a for a in args if a != "out"]
                self.assertEqual(list(sig.parameters), want)

    def test_every_c_function_is_bound(self) -> None:
        header = (ROOT / "capi/include/ricemath_constants.h").read_text()
        source = "\n".join(
            path.read_text() for path in (ROOT / "python/pyrmathconstants").glob("*.py")
        )
        page = (ROOT / "docs/language-coverage.md").read_text()
        self.assertEqual(missing_c_bindings(header, source, page), set())

    def test_c_coverage_requires_a_reason_and_checks_plain_functions(self) -> None:
        header = "rm_constants_value( rm_constants_value_f32( rm_constants_unknown("
        source = '"rm_constants_value" "rm_constants_unknown"'
        page = "| python | `*_f32` | The forms of this language come with its own task. |"
        self.assertEqual(missing_c_bindings(header, source, page), set())
        for undocumented in (
            "",
            page.replace("python", "perl"),
            page.replace("The forms of this language come with its own task.", ""),
        ):
            self.assertEqual(
                missing_c_bindings(header, source, undocumented), {"rm_constants_value_f32"}
            )
        self.assertEqual(
            missing_c_bindings(header, '"rm_constants_unknown"', page), {"rm_constants_value"}
        )
        self.assertEqual(
            missing_c_bindings(header, '"rm_constants_value"', page), {"rm_constants_unknown"}
        )
        self.assertEqual(
            missing_c_bindings("rm_constants_orphan_f32(", "", page), {"rm_constants_orphan_f32"}
        )

    def test_licences_and_version(self) -> None:
        toml = (ROOT / "python/pyproject.toml").read_text()
        cargo = (ROOT / "Cargo.toml").read_text()
        version = re.search(r'^version = "([^"]+)"', cargo, re.MULTILINE)
        assert version
        self.assertIn(f'version = "{version.group(1)}"', toml)
        self.assertEqual(rm.__version__, version.group(1))
        self.assertIn("MIT OR Apache-2.0", toml)
        self.assertIn('requires-python = ">=3.10"', toml)
        self.assertTrue((ROOT / "python/pyrmathconstants/py.typed").exists())


class TestReplay(unittest.TestCase):
    def _constant(self, r: list[str]) -> None:
        i = int(r[1])
        m = rm.measured(i)
        self.assertEqual((bits(m.value), bits(m.std_dev)), (r[3], r[4]), r[2])
        self.assertEqual(bits(rm.value(i)), r[3])
        self.assertEqual(bits(rm.uncertainty(i)), r[4])
        self.assertEqual(bits(rm.relative_uncertainty(i)), r[5])
        self.assertEqual(rm.is_exact(i), r[6] == "1")
        self.assertEqual(rm.unit(i), r[7])
        self.assertEqual(rm.name(i), r[8])
        self.assertEqual(rm.key(i), r[2])
        self.assertEqual(rm.from_key(r[2]), i)
        self.assertEqual(rm.find(r[2]), i)

    def _year(self, r: list[str]) -> None:
        i, y = int(r[1]), int(r[2])
        if r[3] == "err":
            for f in (rm.value_in, rm.measured_in, rm.is_exact_in):
                with self.assertRaises(rm.ConstantsError):
                    f(i, y)
            return
        m = rm.measured_in(i, y)
        self.assertEqual((bits(m.value), bits(m.std_dev)), (r[3], r[4]))
        self.assertEqual(bits(rm.value_in(i, y)), r[3])
        self.assertEqual(rm.is_exact_in(i, y), r[5] == "1")

    def _sigma(self, r: list[str]) -> None:
        i, a, b = int(r[1]), int(r[2]), int(r[3])
        if r[4] == "err":
            with self.assertRaises(rm.ConstantsError):
                rm.change_in_sigma(i, a, b)
        else:
            self.assertEqual(bits(rm.change_in_sigma(i, a, b)), r[4])

    def _named(self, r: list[str]) -> None:
        self.assertEqual(bits(getattr(rm, r[1])()), r[2], r[1])
        m = getattr(rm, r[1] + "_u")()
        self.assertEqual((bits(m.value), bits(m.std_dev)), (r[2], r[3]), r[1])

    def test_python_equals_rust_bit_for_bit(self) -> None:
        path = os.environ.get("RUST_RESULTS")
        if not path:
            self.skipTest("RUST_RESULTS not set (tools/gate.sh sets it)")
        rows = [line.split("\t") for line in Path(path).read_text().splitlines() if line]
        handlers: dict[str, Callable[[list[str]], None]] = {
            "constant": self._constant,
            "year": self._year,
            "sigma": self._sigma,
            "named": self._named,
            "year_main": lambda r: self.assertEqual(rm.codata_year(), int(r[1])),
            "years": lambda r: self.assertEqual(
                rm.years(), [int(x) for x in r[1].strip("[]").split(",")]
            ),
        }
        checks = 0
        for r in rows:
            if r[0] in handlers:
                handlers[r[0]](r)
            checks += 1
        self.assertGreater(checks, 1000)

    def test_oracle_fixtures(self) -> None:
        def table(name: str) -> list[dict[str, str]]:
            with (ROOT / "tests/data" / name).open(newline="") as f:
                return list(csv.DictReader(f, delimiter="\t"))

        for row in table("named_constants.tsv"):
            want = float(row["expected"])
            got = getattr(rm, row["function"])()
            self.assertLessEqual(abs(got - want), 1e-15 * abs(want), row["function"])
            self.assertEqual(rm.measured(row["key"]).std_dev, float(row["uncertainty"]))
        for row in table("earlier_years.tsv"):
            want = float(row["expected"])
            year = int(row["year"])
            if row["kind"] == "value":
                got = rm.value_in(row["key"], year)
                tol = 1e-15 * abs(want)
            else:
                from_year = int(row["from_year"])
                got = rm.change_in_sigma(row["key"], from_year, year)
                m = rm.measured_in(row["key"], from_year)
                tol = 3e-16 * abs(m.value) / m.std_dev + 1e-12 * abs(want)
            self.assertLessEqual(abs(got - want), tol, str(row))
        for row in table("codata_relations.tsv"):
            self.assertEqual(rm.key(rm.from_key(row["key"])), row["key"])


class TestErrors(unittest.TestCase):
    def check(self, fn: object, argument: str) -> rm.ConstantsError:
        assert callable(fn)
        with self.assertRaises(rm.ConstantsError) as cm:
            fn()
        e = cm.exception
        self.assertEqual(e.name, argument)
        self.assertTrue(e.reason)
        self.assertIn(e.kind, {"invalid_input", "length", "overflow", "null_pointer", "internal"})
        self.assertIsInstance(e, ValueError)
        return e

    def test_rejected_inputs_name_argument_and_reason(self) -> None:
        self.assertEqual(self.check(lambda: rm.value(100000), "c").kind, "invalid_input")
        self.check(lambda: rm.value(-1), "c")
        self.check(lambda: rm.value(1.5), "c")  # type: ignore[arg-type]
        self.check(lambda: rm.value_in(0, 2018), "year")
        self.check(lambda: rm.value_in(0, 70000), "year")
        self.check(lambda: rm.change_in_sigma("planck", 2022, 2014), "from_year")
        self.check(lambda: rm.change_in_sigma("planck", 2014, 2018), "to_year")
        self.check(lambda: rm.find("no such constant"), "text")
        self.check(lambda: rm.from_key("Planck"), "text")
        self.check(lambda: rm.find("x" * 300), "text")

    def test_overflow_is_also_overflow_error(self) -> None:
        with self.assertRaises(OverflowError) as cm:
            rm.value(2**40)
        self.assertIsInstance(cm.exception, rm.ConstantsError)
        self.assertEqual(cm.exception.name, "c")  # type: ignore[attr-defined]

    def test_works_after_errors(self) -> None:
        for n in range(2000):
            with self.assertRaises(rm.ConstantsError):
                rm.find("nope")
            rm.name(n % 200)
        self.assertEqual(rm.value("speed_of_light"), 299792458.0)


class TestThreads(unittest.TestCase):
    def test_four_threads(self) -> None:
        expected = [rm.measured(i) for i in rm.list()]

        def work(_: int) -> bool:
            ok = True
            for _ in range(20):
                ok &= [rm.measured(i) for i in rm.list()] == expected
                ok &= rm.name(0) == rm.name("speed_of_light")
                try:
                    rm.find("nope")
                except rm.ConstantsError as e:
                    ok &= e.name == "text"
            return ok

        with ThreadPoolExecutor(4) as pool:
            self.assertTrue(all(pool.map(work, range(4))))


if __name__ == "__main__":
    unittest.main()
