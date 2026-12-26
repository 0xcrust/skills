import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from teaching import audit


class TeachingTests(unittest.TestCase):
    def inspect(self, content):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "01-chapter.md"
            path.write_text(content)
            return audit(path)

    def test_sample_lesson(self):
        sample = (ROOT / "references/format.md").read_text().split("## Worked example")[1]
        summary, issues = self.inspect(sample.split("## Marker rules")[0])
        self.assertIn("4 nonblank", summary)
        self.assertEqual(issues, [])

    def test_output_and_comments_do_not_count_as_prose(self):
        summary, issues = self.inspect("~~~\n" + "output " * 100 +
            "\n~~~\n<!-- file: a -->\n~~~\n# a comment\nx = 1\n~~~\n")
        self.assertEqual(summary, "0 prose words / 2 nonblank listing lines")
        self.assertTrue(issues)

    def test_long_listing_even_with_prose(self):
        _, issues = self.inspect("before " * 300 + "\n<!-- append: a -->\n~~~\n" +
            "value\n" * 26 + "~~~\n" + "after " * 200)
        self.assertEqual(len(issues), 1)
        self.assertIn("split", issues[0])

    def test_intro_cannot_replace_local_walkthrough(self):
        _, issues = self.inspect("before " * 200 + "\n<!-- file: a -->\n~~~\nx\n~~~\n")
        self.assertEqual(len(issues), 1)
        self.assertIn("walk through", issues[0])
