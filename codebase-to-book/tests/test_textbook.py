from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from experiments import experiments, verify
from replay import apply
from teaching import audit


class TextbookTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tree = Path(tmp.name)
        self.chapter = self.tree / "chapter.md"

    def test_exemplar_runs_without_shipping_experiment(self):
        sample = ROOT / "examples/01-readings.md"
        self.assertEqual(audit(sample)[1], [])
        items = list(experiments(sample))
        self.assertEqual(len(items), 2)
        for item in items:
            verify(*item)
        cmd = apply(sample, self.tree, self.tree, [])
        self.assertEqual(sorted(p.name for p in self.tree.iterdir()), ["readings.py", "test_readings.py"])
        subprocess.run(cmd, shell=True, cwd=self.tree, check=True)
        result = subprocess.check_output(
            [sys.executable, "-c", 'from readings import temperatures; print(temperatures(["21,1", "9,24", ","]))'],
            text=True, cwd=self.tree)
        self.assertEqual(result, "[21, 19, 24]\n")

    def test_incomplete_experiment(self):
        self.chapter.write_text("<!-- experiment: a.py -->\n~~~\npass\n~~~\n")
        with self.assertRaisesRegex(ValueError, "incomplete"):
            list(experiments(self.chapter))

    def test_reject_scratch_escape(self):
        self.chapter.write_text("<!-- experiment: ../a.py -->\n~~~\npass\n~~~\n")
        with self.assertRaisesRegex(ValueError, "invalid"):
            list(experiments(self.chapter))

    def test_wrong_output(self):
        with self.assertRaisesRegex(ValueError, "stdout differs"):
            verify("a.py", "print(1)", "python3 a.py", "2\n")

    def test_advisory_warnings_and_parse_errors(self):
        cmd = [sys.executable, "-B", str(ROOT / "scripts/teaching.py"), str(self.chapter)]
        self.chapter.write_text("<!-- file: a -->\n~~~\n1\n~~~\n")
        self.assertEqual(subprocess.run(cmd, capture_output=True).returncode, 0)
        self.assertEqual(subprocess.run(cmd + ["--strict"], capture_output=True).returncode, 1)
        self.chapter.write_text("~~~\n")
        self.assertEqual(subprocess.run(cmd, capture_output=True).returncode, 1)
