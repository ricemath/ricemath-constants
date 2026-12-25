"""Tests of tools/check_exact_numbers.py. Run: python3 -I tools/test_check_exact_numbers.py"""
import importlib.util
import tempfile
import sys
import unittest
from pathlib import Path

SPEC = importlib.util.spec_from_file_location("check_exact_numbers", Path(__file__).with_name("check_exact_numbers.py"))
assert SPEC is not None and SPEC.loader is not None
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


def run(source, tsv=None):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "src" / "a.rs").write_text(source)
        if tsv is not None:
            (root / "spec").mkdir()
            (root / "spec" / "constants.tsv").write_text(tsv)
        return CHECK.check(root)


class CheckExactNumbers(unittest.TestCase):
    def test_binary_exact_and_power_of_ten_pass(self):
        self.assertEqual(run("const A: f64 = 0.5; const B: f64 = 1e44; const C: f64 = 2.0;\n"), [])

    def test_rounded_decimal_stops(self):
        problems = run("fn f() -> f64 {\n    0.009876543209876543\n}\n")
        self.assertEqual(len(problems), 1)
        self.assertIn("src/a.rs:2", problems[0])
        self.assertIn("0.009876543209876543", problems[0])

    def test_negative_power_of_ten_stops(self):
        self.assertEqual(len(run("const A: f64 = 1e-7;\n")), 1)

    def test_number_of_a_source_passes(self):
        tsv = "key\tvalue\nx\t6.674e-11\n"
        self.assertEqual(run("const G: f64 = 6.674e-11;\n", tsv), [])
        self.assertEqual(len(run("const G: f64 = 6.675e-11;\n", tsv)), 1)

    def test_marks(self):
        self.assertEqual(run("const A: f64 = 0.1; // exact-ok: tolerance\n"), [])
        block = "// exact-ok-begin: generator\nconst A: f64 = 0.1;\n// exact-ok-end\nconst B: f64 = 0.2;\n"
        problems = run(block)
        self.assertEqual(len(problems), 1)
        self.assertIn("src/a.rs:4", problems[0])

    def test_comments_strings_and_tests_are_not_read(self):
        source = '// 0.1\n/* 0.2 */\nconst S: &str = "0.3";\nconst A: f64 = 0.5;\n#[cfg(test)]\nconst T: f64 = 0.7;\n'
        self.assertEqual(run(source), [])

    def test_the_crate_passes(self):
        self.assertEqual(CHECK.check(Path(__file__).resolve().parent.parent), [])


result = unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(CheckExactNumbers))
sys.exit(0 if result.wasSuccessful() else 1)
