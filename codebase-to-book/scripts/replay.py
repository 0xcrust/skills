#!/usr/bin/env python3
"""Replay a book's snippets into BOOK/.replay, run checks, compare with the source."""
import argparse, json, os, pathlib, re, shutil, subprocess, sys, tempfile

MARK = re.compile(r"^<!--\s*(file|edit|append|delete|copy|check):\s*(.+?)\s*-->\s*$")
FENCE = re.compile(r"^(`{3,}|~{3,})")

def block(lines, i):
    while i < len(lines) and not lines[i].strip():
        i += 1
    m = FENCE.match(lines[i]) if i < len(lines) else None
    if not m:
        raise ValueError(f"expected a code block at line {i + 1}")
    body, j = [], i + 1
    while j < len(lines) and lines[j].rstrip() != m[1]:
        body.append(lines[j]); j += 1
    if j == len(lines):
        raise ValueError(f"unclosed code block at line {i + 1}")
    return "".join(l + "\n" for l in body), j + 1

def inside(root, rel):
    if pathlib.Path(rel).is_absolute() or ".." in pathlib.Path(rel).parts:
        raise ValueError(f"expected a project-relative path: {rel}")
    p = (root / rel).resolve()
    if not p.is_relative_to(root.resolve()):
        raise ValueError(f"path escapes the project: {rel}")
    return p

def apply(chapter, tree, source, copied):
    lines = chapter.read_text(encoding="utf-8").split("\n")
    check, i = None, 0
    while i < len(lines):
        if FENCE.match(lines[i]):  # unmarked block: skip, so example markers are ignored
            _, i = block(lines, i)
            continue
        m = MARK.match(lines[i]); i += 1
        if not m:
            continue
        op, arg = m[1], m[2]
        if op == "check":
            if check or not arg.strip():
                raise ValueError("expected one nonempty check override")
            check = arg
            continue
        path = inside(tree, arg)
        # Readers cannot see markers.
        if f"`{arg}`" not in "\n".join(lines[max(0, i - 7):i - 1]):
            raise ValueError(f"name `{arg}` in the prose just above its marker (line {i})")
        path.parent.mkdir(parents=True, exist_ok=True)
        if op == "delete":
            path.unlink()
        elif op == "copy":
            shutil.copy2(inside(source, arg), path)
            copied.append(arg)
        elif op == "edit":
            old, i = block(lines, i)
            new, i = block(lines, i)
            text = path.read_text(encoding="utf-8")
            matches = list(re.finditer("(?=^" + re.escape(old) + ")", text, re.MULTILINE))
            if not old or len(matches) != 1:
                raise ValueError(f"edit of {arg}: expected one unique whole-line match")
            start = matches[0].start()
            path.write_bytes((text[:start] + new + text[start + len(old):]).encode())
        else:
            body, i = block(lines, i)
            if op == "append" and not path.is_file():
                raise ValueError(f"cannot append to missing file {arg}")
            with path.open("ab" if op == "append" else "wb") as f:
                f.write(body.encode())
    return check

def files(root, exclude, tracked=False):
    if tracked and (root / ".git").exists():
        out = subprocess.run(["git", "-C", str(root), "ls-files", "-z"],
                             capture_output=True, text=True, check=True).stdout
        names = [n for n in out.split("\0") if n]
    else:
        names = [p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()]
    return {n for n in names if not set(pathlib.PurePosixPath(n).parts) & exclude}

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("book", type=pathlib.Path)
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--upto", type=int)
    mode.add_argument("--final", action="store_true")
    ap.add_argument("--latest-only", action="store_true", help="check only the --upto chapter")
    a = ap.parse_args()
    if a.latest_only and a.upto is None:
        ap.error("--latest-only requires --upto")
    book = a.book.resolve()
    cfg = json.loads((book / "book.json").read_text(encoding="utf-8"))
    source = (book / cfg["source"]).resolve()
    if not source.is_dir() or source.is_relative_to(book) or book.is_relative_to(source):
        sys.exit("FAIL: source must be an existing directory separate from the book")
    chapters = sorted(book.glob("[0-9][0-9]-*.md"))
    if a.upto is not None:
        chapters = [ch for ch in chapters if int(ch.name[:2]) <= a.upto]
    numbers = [int(ch.name[:2]) for ch in chapters]
    if numbers and numbers[0] == 0:
        numbers.pop(0)
    if not numbers or numbers != list(range(1, len(numbers) + 1)) or (
        a.upto is not None and a.upto != len(numbers)
    ):
        sys.exit("FAIL: expected consecutive chapters starting at 01, optional introduction 00")
    tree = book / ".replay"
    owner = book / ".replay-owner"
    if owner.is_symlink() or tree.is_symlink():
        sys.exit("FAIL: replay workspace cannot be a symlink")
    if tree.exists():
        if not owner.is_file() or owner.read_text() != str(tree):
            sys.exit("FAIL: unrecognized .replay directory, move it aside before replaying")
        shutil.rmtree(tree)
    if owner.exists():
        if not owner.is_file() or owner.read_text() != str(tree):
            sys.exit("FAIL: unexpected .replay-owner file")
    else:
        with owner.open("x") as marker:
            marker.write(str(tree))
    tree.mkdir()
    copied = []
    for ch in chapters:
        try:
            check = apply(ch, tree, source, copied)
        except (ValueError, OSError) as e:
            sys.exit(f"FAIL {ch.name}: {e}")
        if ch.name.startswith("00-"):
            if check or any(tree.iterdir()):
                sys.exit(f"FAIL {ch.name}: keep code and checks in chapter 01")
            continue
        cmd = check or cfg.get("check")
        if check:
            print(f"note {ch.name}: check overridden: {check}")
        if not isinstance(cmd, str) or not cmd.strip() or not any(tree.iterdir()):
            sys.exit(f"FAIL {ch.name}: need project files and a check command")
        if a.latest_only and ch != chapters[-1]:
            continue
        # A build must not supply missing snippets or modify the next chapter's inputs.
        with tempfile.TemporaryDirectory() as tmp:
            work = shutil.copytree(tree, pathlib.Path(tmp) / "project")
            # Shared targets can reuse an earlier chapter’s test binary.
            env = {**os.environ, "CARGO_TARGET_DIR": str(work.parent / "target")}
            if subprocess.run(cmd, shell=True, cwd=work, env=env).returncode:
                sys.exit(f"FAIL {ch.name}: check failed: {cmd}")
        print(f"ok   {ch.name}", flush=True)
    for name in copied:
        print(f"note copied, not taught: {name}")
    if a.final:
        exclude = set(cfg.get("exclude", [])) | {".git"}
        want, got = files(source, exclude, tracked=True), files(tree, exclude)
        if not want:
            sys.exit("FAIL: empty source selection")
        bad = [f"missing: {n}" for n in sorted(want - got)]
        bad += [f"extra:   {n}" for n in sorted(got - want)]
        for name in sorted(want & got):
            original = source / name
            if original.is_symlink() or not original.is_file():
                bad.append(f"unsupported or missing source file: {name}")
            elif original.read_bytes() != (tree / name).read_bytes():
                bad.append(f"differs: {name}")
        if bad:
            sys.exit("\n".join(bad))
        print(f"MATCH: {len(want)} files")

if __name__ == "__main__":
    main()
