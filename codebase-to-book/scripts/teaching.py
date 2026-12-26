#!/usr/bin/env python3
"""Read-only editorial checks for build-along Markdown. Never executes book code."""
import argparse
from pathlib import Path
import re
import sys

from replay import FENCE, MARK, block


def words(line):
    # Exclude headings, HTML markers, inline code and link destinations.
    if line.lstrip().startswith(("#", "<", "|")):
        return 0
    line = re.sub(r"`[^`]*`|\]\([^)]*\)", " ", line)
    return len(re.findall(r"[^\W\d_]+(?:['’-][^\W\d_]+)*", line))


def audit(path):
    lines = path.read_text(encoding="utf-8").split("\n")
    gaps = [0]
    steps = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if FENCE.match(line):
            _, i = block(lines, i)
            continue
        marker = MARK.match(line)
        i += 1
        if not marker or marker[1] not in ("file", "append", "edit"):
            gaps[-1] += words(line)
            continue
        start = i
        bodies = []
        for _ in range(2 if marker[1] == "edit" else 1):
            body, i = block(lines, i)
            bodies.append(body)
        sizes = [sum(bool(row.strip()) for row in b.splitlines()) for b in bodies]
        steps.append((start, max(sizes), sum(sizes), len("".join(bodies).split())))
        gaps.append(0)

    if not steps:
        return "no marked listings", []
    count = sum(s[2] for s in steps)
    total = sum(gaps)
    target = max(count * 10, sum(s[3] for s in steps) + 1)
    issues = []
    if total < target:
        issues.append(f"chapter needs at least {target} prose words for these listings")
    for j, (line, longest, size, _) in enumerate(steps):
        if longest > 25:
            issues.append(f"L{line} split {longest}-line listing")
        if gaps[j] < 15:
            issues.append(f"L{line} explain the need before the change")
        if gaps[j + 1] < max(20, 4 * size):
            issues.append(f"L{line} walk through the result before moving on")
    return f"{total} prose words / {count} nonblank listing lines", issues


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path, help="chapter or book directory")
    path = parser.parse_args().path
    chapters = sorted(path.glob("[0-9][0-9]-*.md")) if path.is_dir() else [path]
    if not chapters:
        parser.error("no numbered chapters found")
    failed = False
    for chapter in chapters:
        try:
            summary, issues = audit(chapter)
        except (OSError, ValueError) as error:
            summary, issues = "cannot audit", [str(error)]
        print(f"{chapter.name}: {summary}")
        if issues:
            failed = True
            print("  " + "; ".join(issues[:5]))
            if len(issues) > 5:
                print(f"  plus {len(issues) - 5} further issues")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
