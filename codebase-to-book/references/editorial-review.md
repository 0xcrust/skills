# Review a chapter in three passes

Read the rendered chapter away from the author's notes. Use a fresh reviewer when available and authorised. Otherwise separate these passes from drafting. For each finding record the passage, the reader's difficulty, and the correction. Fix the manuscript and rerun the affected checks before advancing.

## 1. Beginner

Cover the solution. From the preceding explanation alone, sketch the inputs, output and first decision. Find where a reader would have to guess a directory, command, term, type or premise. Trace one awkward input by hand and compare with the answer. Locate the first point where an experienced reader silently supplies missing knowledge. Teach it there.

## 2. Technical editor

Recreate the reader's state. Check every experiment, failure, caption, unit, diagram, API contract and reference against evidence. Separate a guarantee from an observation. Confirm temporary edits are retired, demonstrations stay out of the product, and the final code still matches. Inspect tests for false confidence. A type check alone says little about an algorithm. For filtered tests confirm the intended names and counts actually ran. A zero exit status with zero matching tests is an unverified claim.

## 3. Developmental editor

Read just the opening, transitions and ending. Does each finding cause the next question? Can the reader explain why the final design is worth its cost? Remove repeated scaffolding. If one section needs several unrelated discoveries, split at a runnable boundary. Ask for a prediction in another setting. Verify that the answer follows from the lesson.

Keep a short entry in `notes/progress.md` with the largest gap found, how it was addressed, the transfer question and any unverified claims. If something remains unresolved, report it. Never award a quality score based on word counts.

## Independent reader trial

Run this at the first meaningful checkpoint and at major integrations or a risky revision. Choose a scope that tests a real question. Reuse a reader's own verified checkpoint across sessions when available. If the user requests a single chapter, keep the evaluation within that scope.

1. Replay through N and keep that exact file tree for comparison. Pick an observable goal and one task that requires a prediction before the solution.
2. From the skill directory run `python3 scripts/reader.py prepare BOOK_DIR NEW_PACKET --upto N`. Add `--asset companion/Cargo.lock` or repeat the option for each required file under `companion/` or `assets/`. Use a fresh destination outside the book. Inspect the result. The tool removes standalone HTML comments outside fences and excludes later chapters, author notes and configuration. It prepares Markdown, not a renderer or access sandbox. Check diagrams, collapsed answers and page layout in the intended renderer separately when available.
3. When delegation is authorised and available, use a fresh reviewer without conversation history. Give them only the reader profile, packet, empty project directory and task below. Exclude the original source, replayed files, solution notes and author hints from their working material. Review code before running it. Otherwise perform a separate visible-only walkthrough and report it as a self-review.
4. After the attempt run `python3 scripts/reader.py compare BOOK_DIR/.replay READER_PROJECT`. Compare the unbuilt tree. A byte match cannot reveal a guessed instruction. Discuss guesses even on a match. Investigate each discrepancy at the first visible step that produced it. Fix the text or code, repeat affected checks and record any issues that remain.
5. Record the scope, reviewer type, exercise prediction, missing knowledge, file comparison and actual check results. Report limits honestly. A model can supply background knowledge that an entry-level human lacks.

### Reader brief

> Use only the supplied material to perform the task. Work from the beginning in reading order. Reconstruct the project from visible instructions and keep scratch demonstrations separate. Before looking at a solution, record your prediction or attempt. Note each assumption you had to supply, the first confusing passage, and what you expected instead. If blocked, report the smallest missing fact. Keep the original attempt intact. Run reviewed checks in a disposable copy if authorised and report what actually ran. Leave the unbuilt project for comparison.
