# Book format

Keep the book, clean source snapshot and companion files in separate sibling directories. Reserve `book/.replay` for the script. It is recreated on each run. If upgrading or relocating a book, move any old `.replay` and `.replay-owner` aside first. Omit both and `.cache` from reader distributions. Keep author notes in `book/notes/`.

Create `book/book.json` with a default check that exits nonzero on failure. For example:

```json
{"source": "../project-copy", "check": "cargo test --locked", "exclude": [".git", "target"]}
```

The source path is relative to the book. A Git snapshot uses tracked files. Other snapshots use all files. Exclusions match entire path components on both sides. Review the list for accidental omissions. Checks run in fresh temporary copies of the reconstructed project, so include any setup each check needs. Use finite smoke tests, avoiding commands that wait for a server to exit. Review all commands before running replay. A temporary directory does not sandbox execution.

Use `00-introduction.md` for orientation only and `01-<slug>.md`, `02-<slug>.md` and so on for consecutive chapters. Run `--upto N` to check the entire prefix, adding `--latest-only` for faster drafting. Run `--final` for all chapters and source comparison.

Before the first listing, teach the visible verbs used in the chapters. For example, “Create starts a new file. Append adds to its end. Replace swaps the first block for the second.” Explain how to preserve blank lines at the edges of a block and the required final newline. When the reader has attempted an exercise, say whether the printed solution replaces their work. Avoid asking them to paste a definition twice.

## Worked example

HTML comments disappear in rendered Markdown. Give the operation and exact backticked path in visible prose immediately before each marker. Explain that readers create any missing parent directories. Leave a blank line after the marker. Unmarked blocks are ignored by replay.

Imagine a welcome screen with a box for your name. If you type Ada, the screen should say “Hello Ada”. If you leave the box empty, it should say “Hello visitor”. We can work out the message without building the screen. That gives us a small piece we can test on its own.

Start with the case where someone enters a name. We need a function that accepts the text from the box and gives the finished greeting back to its caller. Create `greet.py` with this first version.

<!-- file: greet.py -->

```python
def greet(name):
    return "Hello " + name
```

Follow the call `greet("Ada")`. Inside the function, `name` holds the text `"Ada"`. The plus sign joins two pieces of text. The space inside `"Hello "` keeps the words apart. Returning the joined text lets the screen decide where to display it.

Now trace `greet("")`. The empty pair of quotes represents a string containing zero characters. Joining it to the greeting adds nothing. The result ends in a space and gives the visitor no name.

We need to choose the name before joining the strings. Python treats an empty string as false in a condition. The expression `a or b` gives us `a` when it counts as true and otherwise gives us `b`. That means the expression can supply the actual text we want to use.

In `greet.py`, replace the first block below with the second.

<!-- edit: greet.py -->

```python
    return "Hello " + name
```

```python
    return "Hello " + (name or "visitor")
```

The parentheses make Python choose between the two names first. For Ada, the choice returns the name unchanged. For an empty box, the choice returns `"visitor"`. Without the parentheses Python would join the strings first. Even `"Hello "` is nonempty, so the fallback would never be used.

**Your turn.** What would happen if someone entered a single space? Think about how many characters the box contains.

A space counts as one character. The fallback only handles empty text. If we later decide to ignore spaces we will need a separate rule.

Run this from the project root. The `-c` option runs the quoted Python instructions. Each `assert` stops the command if the comparison is false. The first checks our fix and the second guards against accidentally greeting everyone as a visitor.

<!-- check: python3 -c 'from greet import greet; assert greet("") == "Hello visitor"; assert greet("Ada") == "Hello Ada"' -->

```sh
python3 -c 'from greet import greet; assert greet("") == "Hello visitor"; assert greet("Ada") == "Hello Ada"'
```

A successful run prints nothing. If the first comparison fails, check whether the closing parenthesis comes after the fallback name. If both comparisons pass, the screen can now use one function for both cases.

## Marker rules

- Put markers and fences at column one. Use matching fences longer than any nested fences. Use complete UTF-8 lines with LF endings. No omitted imports, placeholder ellipses or “rest unchanged”.
- `file` creates or replaces a whole file. `edit` replaces a unique sequence of complete lines. Include enough unchanged context to disambiguate. `<!-- append: path -->` adds one block to an existing file.
- `<!-- delete: path -->` removes a file. `<!-- copy: path -->` takes the same path from the snapshot. Both need visible instructions. For copies name the reader's companion file and destination. Neither consumes a block.
- `check` overrides the default for one chapter. Show the command even when using the default. Keep shell commands on one line in markers.
- Final comparison checks regular file paths and exact bytes. File modes, symlinks and submodules require separate handling. Explain any required permissions to readers. If source text uses different line endings or lacks a final newline, document any normalization of the teaching snapshot and report it explicitly.

## Independent experiments

For a reproducible one-file demonstration with stable output, follow [the sample](../examples/01-readings.md). In prose tell readers to use an empty scratch directory outside the project. Give three visible fenced blocks, each preceded by its own marker. Intervening explanation is welcome.

1. `<!-- experiment: cut.py -->` before the full scratch file, using a plain filename.
2. `<!-- run -->` before a single shell command that finishes within 60 seconds.
3. `<!-- stdout -->` before the complete, captured standard output including its final newline.

Project replay ignores these blocks. Run `python3 /path/to/skill/scripts/experiments.py BOOK_DIR` to list commands. Read the programs and commands first. Add `--run` only for trusted, authorised execution. Each run uses a fresh temporary working directory with local permissions. Compare variable output, multi-file demonstrations and intentional failures manually in a disposable copy. Record what was tested.
