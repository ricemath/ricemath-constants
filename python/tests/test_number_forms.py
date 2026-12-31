"""Coverage and errors of the forms in the shared number-form list."""

import csv
import inspect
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
    import re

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
                self.assertTrue(inspect.getdoc(fn))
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

    def test_real_arguments_and_unlisted_forms_are_refused(self) -> None:
        """There is no ratio input: named getters reject all supplied arguments."""
        for row in rows():
            if row["module"] != "named":
                continue
            for suffix in ("", "_f32"):
                fn = getattr(rm, row["function"] + suffix)
                for value in (2**53 + 1, Fraction(1, 2), True):
                    with self.subTest(function=fn.__name__, value=value):
                        with self.assertRaises(TypeError):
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
                        changed: list[Any] = list(args)
                        changed[index] = bad
                        with self.subTest(function=fn.__name__, index=index, value=bad):
                            with self.assertRaises(rm.ConstantsError):
                                fn(*changed)

    def test_output_above_f32_range_is_an_error(self) -> None:
        """A tabulated output above the f32 range raises the overflow exception."""
        # Choose the input from the existing table, without introducing fixture numbers.
        constant = max(rm.list(), key=rm.value)
        self.assertGreater(rm.value(constant), float.fromhex("0x1.fffffep127"))
        for fn in (rm.value_in_f32, rm.measured_in_f32):
            with self.subTest(function=fn.__name__):
                with self.assertRaises(rm.ConstantsOverflowError) as caught:
                    fn(constant, rm.codata_year())
                self.assertEqual(caught.exception.kind, "overflow")
                self.assertTrue(caught.exception.reason)
        self.assertEqual(rm.speed_of_light_f32(), rounded(rm.speed_of_light()))

    def test_import_does_not_load_numpy(self) -> None:
        """The forms work using only the Python standard library."""
        run = subprocess.run(
            [sys.executable, "-S", "-c", "import pyrmathconstants; import sys; "
             "assert not any(n == 'numpy' or n.startswith('numpy.') for n in sys.modules); "
             "pyrmathconstants.speed_of_light_f32()"],
            check=False, capture_output=True, text=True,
        )
        self.assertEqual(run.returncode, 0, run.stderr)


if __name__ == "__main__":
    unittest.main()
