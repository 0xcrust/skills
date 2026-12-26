"""Run with python3 -m unittest discover -s tests."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class ReplayTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.book = Path(tmp.name) / "book"
        self.source = self.book.parent / "source"
        self.book.mkdir()
        self.source.mkdir()
        self.first = self.book / "01-start.md"
        self.second = self.book / "02-finish.md"
        self.first.write_text("Create `value`.\n<!-- file: value -->\n~~~\none\n~~~\n"
                              "<!-- check: grep -qx one value && touch artifact -->\n")
        self.second.write_text("Change `value`.\n<!-- edit: value -->\n~~~\none\n~~~\n~~~\ntwo\n~~~\n")
        (self.source / "value").write_text("two\n")
        self.configure("test ! -e artifact && grep -qx two value")

    def configure(self, command):
        (self.book / "book.json").write_text(json.dumps({"source": "../source", "check": command}))

    def replay(self, *args, failure=None):
        run = subprocess.run([sys.executable, str(ROOT / "scripts/replay.py"), str(self.book), *args],
                             text=True, capture_output=True)
        if failure:
            self.assertNotEqual(run.returncode, 0)
            self.assertIn(failure, run.stderr)
        else:
            self.assertEqual(run.returncode, 0, run.stderr)
        return run.stdout

    def test_documented_example(self):
        self.second.unlink()
        self.first.write_text((ROOT / "references/format.md").read_text().split("## Worked example")[1]
                              .split("## Marker rules")[0])
        (self.source / "value").unlink()
        (self.source / "greet.py").write_text('def greet(name):\n    return "Hello " + (name or "visitor")\n')
        self.replay("--final")

    def test_clean_checks_and_exact_bytes(self):
        self.replay("--final")
        (self.source / "value").write_text("two\n\n")
        self.replay("--final", failure="differs: value")

    def test_build_cannot_supply_missing_code(self):
        self.configure("touch missing")
        (self.source / "missing").touch()
        self.replay("--final", failure="missing: missing")

    def test_draft_checks_only_selected_chapter(self):
        self.first.write_text(self.first.read_text().replace("grep -qx one", "grep -qx wrong"))
        self.replay("--upto", "2", "--latest-only")
        self.replay("--final", failure="01-start.md: check failed")

    def test_missing_check_or_chapter(self):
        self.configure(None)
        self.replay("--final", failure="check command")
        self.replay("--upto", "3", failure="consecutive")
        self.first.unlink()
        self.replay("--final", failure="consecutive")

    def test_ambiguous_edit(self):
        self.first.write_text(self.first.read_text().replace("\none\n", "\none\none\n"))
        self.replay("--final", failure="unique whole-line match")

    def test_escape(self):
        self.first.write_text("Create `../outside`.\n<!-- file: ../outside -->\n~~~\nx\n~~~\n")
        self.replay("--final", failure="project-relative")

    def test_preserve_unrelated_directory(self):
        tree = self.book / ".replay"
        tree.mkdir()
        (tree / "draft").write_text("keep")
        self.replay("--final", failure="unrecognized")
        self.assertEqual((tree / "draft").read_text(), "keep")

    def test_build_targets_are_private_to_each_check(self):
        self.first.write_text(self.first.read_text().replace(
            "touch artifact", 'mkdir -p "$CARGO_TARGET_DIR" && touch "$CARGO_TARGET_DIR/stale"'))
        self.configure('test ! -e "$CARGO_TARGET_DIR/stale"')
        self.replay("--final")
