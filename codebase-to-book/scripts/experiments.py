#!/usr/bin/env python3
"""Check standalone textbook experiments. Inspect commands before opting into execution."""
import argparse
from pathlib import Path
import re
import subprocess
import tempfile

from replay import FENCE, block

START = re.compile(r"^<!-- experiment: ([A-Za-z0-9_][A-Za-z0-9_.-]*) -->$")


def experiments(chapter):
    lines = chapter.read_text(encoding="utf-8").split("\n")
    pending = None
    i = 0
    while i < len(lines):
        line = lines[i]
        if FENCE.match(line):
            _, i = block(lines, i)
            continue
        i += 1
        if line.startswith("<!-- experiment:"):
            match = START.fullmatch(line)
            if pending or not match:
                raise ValueError(f"line {i}: invalid or overlapping experiment")
            code, i = block(lines, i)
            pending = [match[1], code]
        elif line in ("<!-- run -->", "<!-- stdout -->"):
            length = 2 if line == "<!-- run -->" else 3
            if not pending or len(pending) != length:
                raise ValueError(f"line {i}: unexpected {line}")
            body, i = block(lines, i)
            if length == 2:
                if not body.strip() or len(body.splitlines()) != 1:
                    raise ValueError("expected one visible command")
                pending.append(body.strip())
            else:
                yield (*pending, body)
                pending = None
    if pending:
        raise ValueError(f"incomplete experiment for {pending[0]}")


def verify(name, code, command, expected):
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / name).write_text(code, encoding="utf-8")
        result = subprocess.run(command, cwd=tmp, shell=True, text=True,
                                capture_output=True, timeout=60)
        if result.returncode:
            raise ValueError(f"{name}: command failed ({result.returncode}) {result.stderr}")
        if result.stdout != expected:
            raise ValueError(f"{name}: stdout differs, observed {result.stdout!r}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path)
    parser.add_argument("--run", action="store_true", help="execute reviewed commands with local permissions")
    args = parser.parse_args()
    files = sorted(args.path.glob("[0-9][0-9]-*.md")) if args.path.is_dir() else [args.path]
    if not files:
        parser.error("no numbered chapters found")
    count = 0
    for path in files:
        try:
            for item in experiments(path):
                print(f"{path.name} {item[0]}: {item[2]}", flush=True)
                if args.run:
                    verify(*item)
                count += 1
        except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
            parser.error(f"{path.name}: {exc}")
    print(f"{count} experiments {'verified' if args.run else 'listed only'}")


if __name__ == "__main__":
    main()
