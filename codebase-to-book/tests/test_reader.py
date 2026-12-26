from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from reader import compare, prepare, visible
from replay import apply, block
from experiments import experiments, verify
from teaching import audit


class ReaderTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        base = Path(temporary.name)
        self.book = base / "book"
        self.book.mkdir()
        self.packet = base / "packet"
        self.chapter = self.book / "01-first.md"
        self.chapter.write_text("Create `a`.\n<!-- file: a -->\n~~~\n<!-- literal -->\n~~~\n")

    def test_packet_excludes_author_material(self):
        for name in ["00-intro.md", "02-later.md", "book.json", "notes/map.md",
                     ".replay/a", "companion/input", "companion/other"]:
            p = self.book / name
            p.parent.mkdir(exist_ok=True)
            p.write_bytes(b"example")
        prepare(self.book, self.packet, 1, ["companion/input"])
        actual = {p.relative_to(self.packet).as_posix() for p in self.packet.rglob("*") if p.is_file()}
        self.assertEqual(actual, {"00-intro.md", "01-first.md", "companion/input"})
        self.assertEqual((self.packet / self.chapter.name).read_text(),
                         "Create `a`.\n~~~\n<!-- literal -->\n~~~\n")

    def test_no_overwrite_or_missing_chapters(self):
        with self.assertRaises(ValueError):
            prepare(self.book, self.packet, 2, [])
        self.packet.mkdir()
        with self.assertRaises(FileExistsError):
            prepare(self.book, self.packet, 1, [])

    def test_no_author_files_or_symlinks_as_assets(self):
        (self.book / "companion").mkdir()
        (self.book / "book.json").write_text("private")
        (self.book / "companion/leak").symlink_to(self.book / "book.json")
        for asset in ["book.json", "companion/leak", "companion/../book.json"]:
            with self.assertRaises(ValueError):
                prepare(self.book, self.packet, 1, [asset])

    def test_multiline_comment_and_bad_fence(self):
        self.assertEqual(visible("a\n<!-- secret\nsecret -->\nb"), "a\nb")
        with self.assertRaises(ValueError):
            visible("~~~\ncode")

    def test_compare_reports_exact_discrepancies(self):
        self.packet.mkdir()
        (self.packet / "extra").touch()
        self.assertEqual(compare(self.book, self.packet), ["missing: 01-first.md", "extra: extra"])
        (self.packet / self.chapter.name).write_text(self.chapter.read_text().rstrip())
        self.assertIn("differs: 01-first.md", compare(self.book, self.packet))

    def test_cumulative_sample_and_optional_solution(self):
        sample = ROOT / "examples/02-two-stations.md"
        for item in experiments(sample):
            verify(*item)
        self.assertEqual(audit(sample)[1], [])
        apply(ROOT / "examples/01-readings.md", self.book, self.book, [])
        command = apply(sample, self.book, self.book, [])
        subprocess.run(command, shell=True, cwd=self.book, check=True)
        self.assertFalse((self.book / "batch.py").exists())
        lines = sample.read_text().split("\n")
        start = next(i for i, line in enumerate(lines) if "Create `batch.py`" in line)
        program, _ = block(lines, start + 1)
        (self.book / "batch.py").write_text(program)
        subprocess.run([sys.executable, "batch.py"], cwd=self.book, check=True)
