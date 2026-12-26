#!/usr/bin/env python3
"""Prepare visible chapters for a reader trial or compare a reader's tree to replay."""
import argparse
from pathlib import Path
import shutil

from replay import FENCE, block


def visible(text):
    """Remove standalone author comments while preserving literal examples in fences."""
    lines = text.split("\n")
    kept = []
    i = 0
    while i < len(lines):
        line = lines[i]
        if FENCE.match(line):
            _, end = block(lines, i)
            kept.extend(lines[i:end])
            i = end
        elif line.lstrip().startswith("<!--"):
            start = i
            while i < len(lines) and "-->" not in lines[i]:
                i += 1
            if i == len(lines) or not lines[i].rstrip().endswith("-->"):
                raise ValueError(f"expected standalone comment at line {start + 1}")
            i += 1
        else:
            kept.append(line)
            i += 1
    return "\n".join(kept)


def prepare(book, output, upto, assets):
    book = book.resolve()
    if output.resolve().is_relative_to(book):
        raise ValueError("use a new directory outside the book")
    chapters = sorted(p for p in book.glob("[0-9][0-9]-*.md") if int(p.name[:2]) <= upto)
    numbers = [int(p.name[:2]) for p in chapters]
    if not 1 <= upto <= 99 or numbers not in (list(range(1, upto + 1)), list(range(upto + 1))):
        raise ValueError("expected consecutive chapters through --upto and optional introduction")
    files = {}
    for p in chapters + [book / path for path in assets]:
        if not p.is_file() or p.resolve() != p or not p.is_relative_to(book):
            raise ValueError(f"invalid chapter or reader asset: {p}")
        if p not in chapters and p.relative_to(book).parts[0] not in ("assets", "companion"):
            raise ValueError(f"reader assets must be under assets/ or companion/: {p}")
        files[p.relative_to(book)] = visible(p.read_text(encoding="utf-8")) if p in chapters else None
    output.mkdir()
    for name, text in files.items():
        dest = output / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        if text is None:
            shutil.copyfile(book / name, dest)
        else:
            dest.write_text(text, encoding="utf-8")


def inventory(root):
    if not root.is_dir() or root.is_symlink():
        raise ValueError(f"expected project directory: {root}")
    names = set()
    for p in root.rglob("*"):
        if p.is_symlink():
            raise ValueError(f"review symlink manually: {p}")
        if p.is_file():
            names.add(p.relative_to(root))
    return names


def compare(expected, actual):
    if expected.resolve() == actual.resolve():
        raise ValueError("compare two different trees")
    want, got = inventory(expected), inventory(actual)
    if not want:
        raise ValueError("empty reference tree")
    problems = [f"missing: {p}" for p in sorted(want - got)]
    problems.extend(f"extra: {p}" for p in sorted(got - want))
    problems.extend(f"differs: {p}" for p in sorted(want & got)
                    if (expected / p).read_bytes() != (actual / p).read_bytes())
    return problems


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    modes = cli.add_subparsers(dest="mode", required=True)
    packet = modes.add_parser("prepare")
    packet.add_argument("book", type=Path)
    packet.add_argument("output", type=Path)
    packet.add_argument("--upto", required=True, type=int)
    packet.add_argument("--asset", action="append", default=[], help="one file under companion/ or assets/")
    check = modes.add_parser("compare")
    check.add_argument("reference", type=Path)
    check.add_argument("reader", type=Path)
    args = cli.parse_args()
    try:
        if args.mode == "prepare":
            prepare(args.book, args.output, args.upto, args.asset)
            print(f"Prepared {args.output}. Inspect before sharing with the reviewer.")
        else:
            problems = compare(args.reference, args.reader)
            if problems:
                raise SystemExit("\n".join(problems))
            print("MATCH: reader and replay files agree")
    except (ValueError, OSError) as error:
        cli.error(str(error))


if __name__ == "__main__":
    main()
