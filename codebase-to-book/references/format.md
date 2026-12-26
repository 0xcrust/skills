# Book format

Keep the book, clean source snapshot and companion files in separate sibling directories. Reserve `book/.replay` for the script. It is recreated on each run. If upgrading or relocating a book, move any old `.replay` and `.replay-owner` aside first. Omit both and `.cache` from reader distributions. Keep author notes in `book/notes/`.

Create `book/book.json` with a default check that exits nonzero on failure. For example:

```json
{"source": "../project-copy", "check": "cargo test --locked", "exclude": [".git", "target"]}
```

The source path is relative to the book. A Git snapshot uses tracked files. Other snapshots use all files. Exclusions match entire path components on both sides. Review the list for accidental omissions. Checks run in fresh temporary copies of the reconstructed project, so include any setup each check needs. Use finite smoke tests, avoiding commands that wait for a server to exit. Review all commands before running replay. A temporary directory does not sandbox execution.

Use `00-introduction.md` for orientation only and `01-<slug>.md`, `02-<slug>.md` and so on for consecutive chapters. Run `--upto N` to check the entire prefix, adding `--latest-only` for faster drafting. Run `--final` for all chapters and source comparison.

## Worked example

HTML comments disappear in rendered Markdown. Give the operation and exact backticked path in visible prose immediately before each marker. Explain that readers create any missing parent directories. Leave a blank line after the marker. Unmarked blocks are ignored by replay.

Create `greet.py` with this first version.

<!-- file: greet.py -->

```python
def greet(name):
    return "Hello " + name
```

An empty name leaves a trailing space. In `greet.py`, replace the first block below with the second to give anonymous visitors a greeting.

<!-- edit: greet.py -->

```python
    return "Hello " + name
```

```python
    return "Hello " + (name or "visitor")
```

Run this from the project root. Both assertions must pass.

<!-- check: python3 -c 'from greet import greet; assert greet("") == "Hello visitor"; assert greet("Ada") == "Hello Ada"' -->

```sh
python3 -c 'from greet import greet; assert greet("") == "Hello visitor"; assert greet("Ada") == "Hello Ada"'
```

## Marker rules

- Put markers and fences at column one. Use matching fences longer than any nested fences. Use complete UTF-8 lines with LF endings. No omitted imports, placeholder ellipses or “rest unchanged”.
- `file` creates or replaces a whole file. `edit` replaces a unique sequence of complete lines. Include enough unchanged context to disambiguate. `<!-- append: path -->` adds one block to an existing file.
- `<!-- delete: path -->` removes a file. `<!-- copy: path -->` takes the same path from the snapshot. Both need visible instructions. For copies name the reader's companion file and destination. Neither consumes a block.
- `check` overrides the default for one chapter. Show the command even when using the default. Keep shell commands on one line in markers.
- Final comparison checks regular file paths and exact bytes. File modes, symlinks and submodules require separate handling. Explain any required permissions to readers. If source text uses different line endings or lacks a final newline, document any normalization of the teaching snapshot and report it explicitly.
