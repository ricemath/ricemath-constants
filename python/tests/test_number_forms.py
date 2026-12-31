"""Coverage and errors of the forms in the shared number-form list."""

import csv
import inspect
import re
import struct
import subprocess
import sys
import typing
import unittest
from fractions import Fraction
from pathlib import Path
from typing import Any

import pyrmathconstants as rm

ROOT = Path(__file__).resolve().parents[2]


def rows() -> list[dict[str, str]]:
    with (ROOT / "docs/number-forms.tsv").open(newline="") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def example(row: dict[str, str]) -> list[object]:
    if row["example"] == "()":
        return []
    args = row["example"].split(", ")
    # The metadata uses the Rust variant; the Python binding accepts its index.
    key = re.sub(r"(?<!^)([A-Z])", r"_\1", args[0].removeprefix("Constant::")).lower()
    return [rm.from_key(key), *(int(arg) for arg in args[1:])]


def rounded(value: float) -> float:
    return float(struct.unpack("f", struct.pack("f", value))[0])


class TestNumberForms(unittest.TestCase):
    def test_metadata_coverage_and_examples(self) -> None:
        """Given each metadata row, its promised forms exist and examples agree."""
        promised = {row["function"] + "_f32" for row in rows() if row["f32"] != "-"}
        self.assertEqual({name for name in rm.__all__ if name.endswith("_f32")}, promised)
        self.assertEqual({name for name in vars(rm) if name.endswith("_f32")}, promised)
        for row in rows():
            name = row["function"]
            with self.subTest(function=name):
                self.assertTrue(hasattr(rm, name))
                self.assertEqual(row["ratio"], "-")
                self.assertEqual(row["integer"], "-")
                self.assertFalse(hasattr(rm, name + "_ratio"))
                self.assertFalse(hasattr(rm, name + "_integer"))
                if row["f32"] == "-":
                    self.assertFalse(hasattr(rm, name + "_f32"))
                    continue
                fn = getattr(rm, name + "_f32")
                self.assertTrue(inspect.getdoc(fn) or "")
                self.assertEqual(
                    list(inspect.signature(fn).parameters),
                    list(inspect.signature(getattr(rm, name)).parameters),
                )
                hints = typing.get_type_hints(fn)
                self.assertEqual(hints["return"], rm.Measured if name == "measured_in" else float)
                args = example(row)
                plain = getattr(rm, name)(*args)
                single = fn(*args)
                if isinstance(plain, rm.Measured):
                    self.assertIsInstance(single, rm.Measured)
                    self.assertEqual(single, rm.Measured(*(rounded(x) for x in plain)))
                else:
                    self.assertIs(type(single), float)
                    self.assertEqual(single, rounded(plain))

    def test_named_getters_share_implementation(self) -> None:
        """Named f32 getters share code while retaining their public metadata."""
        getters = [
            getattr(rm, row["function"] + "_f32")
            for row in rows() if row["module"] == "named" and row["f32"] != "-"
        ]
        self.assertEqual(len({fn.__code__ for fn in getters}), 1)
        for fn in getters:
            with self.subTest(function=fn.__name__):
                self.assertEqual(fn.__qualname__, fn.__name__)
                self.assertIn(fn.__name__.removesuffix("_f32"), inspect.getdoc(fn) or "")

    def test_real_arguments_and_unlisted_forms_are_refused(self) -> None:
        """There is no ratio input: named getters reject all supplied arguments."""
        for row in rows():
            if row["module"] != "named":
                continue
            for suffix in ("", "_f32"):
                fn = getattr(rm, row["function"] + suffix)
                for value in (2**53 + 1, Fraction(1, 2), True):
                    with (
                        self.subTest(function=fn.__name__, value=value),
                        self.assertRaises(TypeError),
                    ):
                        fn(value)
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)

    def test_index_and_year_checks(self) -> None:
        """Integer indexes and years are checked before the C conversion."""
        for row in rows():
            if row["module"] != "years" or row["f32"] == "-":
                continue
            args = example(row)
            for suffix in ("", "_f32"):
                fn = getattr(rm, row["function"] + suffix)
                for index in range(len(args)):
                    for bad in (2**53 + 1, True, Fraction(1, 2)):
                        changed: list[Any] = args.copy()
                        changed[index] = bad
                        with (
                            self.subTest(function=fn.__name__, index=index, value=bad),
                            self.assertRaises(rm.ConstantsError),
                        ):
                            fn(*changed)

    def test_argument_above_f32_range_is_an_error(self) -> None:
        """No f32 getter accepts a real argument, including one above its range."""
        above = float.fromhex("0x1p128")
        for row in rows():
            if row["f32"] == "-":
                continue
            fn = getattr(rm, row["function"] + "_f32")
            args = example(row)
            if not args:
                with self.subTest(function=fn.__name__), self.assertRaises(TypeError):
                    fn(above)
            for index in range(len(args)):
                changed: list[Any] = args.copy()
                changed[index] = above
                with (
                    self.subTest(function=fn.__name__, index=index),
                    self.assertRaises(rm.ConstantsError),
                ):
                    fn(*changed)

    def test_plain_error_details_are_preserved(self) -> None:
        """Invalid selectors give the same error kind, name and reason in both forms."""
        for name in ("value_in", "measured_in", "change_in_sigma"):
            plain, single = getattr(rm, name), getattr(rm, name + "_f32")
            tail = [rm.codata_year()] if name == "change_in_sigma" else []
            cases = [[0, 0, *tail], [len(rm.list()), rm.codata_year(), *tail]]
            if tail:
                cases.append([0, rm.years()[-1], rm.years()[0]])
            for args in cases:
                with self.subTest(function=name, args=args):
                    errors = []
                    for fn in (plain, single):
                        with self.assertRaises(rm.ConstantsError) as caught:
                            fn(*args)
                        error = caught.exception
                        errors.append((type(error), error.kind, error.name, error.reason))
                    self.assertEqual(*errors)

    def test_import_does_not_load_numpy(self) -> None:
        """The forms work using only the Python standard library."""
        run = subprocess.run(
            [sys.executable, "-S", "-c", ("import pyrmathconstants; import sys; "
             "assert not any(n == 'numpy' or n.startswith('numpy.') for n in sys.modules); "
             "pyrmathconstants.speed_of_light_f32()")],
            check=False, capture_output=True, text=True,
        )
        self.assertEqual(run.returncode, 0, run.stderr)


if __name__ == "__main__":
    unittest.main()
