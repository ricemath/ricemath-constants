"""The package carries assistant.json, equal to docs/assistant/functions.json."""

import json
import unittest
from importlib.resources import files
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class AssistantFile(unittest.TestCase):
    """The assistant file is in the package and is the copy of the document."""

    def test_package_has_the_same_file(self) -> None:
        """The package file is equal to docs/assistant/functions.json."""
        packaged = files("pyrmathconstants").joinpath("assistant.json").read_bytes()
        self.assertEqual(packaged, (ROOT / "docs/assistant/functions.json").read_bytes())
        self.assertEqual(json.loads(packaged)["library"], "pyrmathconstants")


if __name__ == "__main__":
    unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(AssistantFile))
