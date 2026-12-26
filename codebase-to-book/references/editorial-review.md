# Review a chapter in three passes

Read the rendered chapter away from the author's notes. Use a fresh reviewer when available and authorised. Otherwise separate these passes from drafting. For each finding record the passage, the reader's difficulty, and the correction. Fix the manuscript and rerun the affected checks before advancing.

## 1. Beginner

Cover the solution. From the preceding explanation alone, sketch the inputs, output and first decision. Find where a reader would have to guess a directory, command, term, type or premise. Trace one awkward input by hand and compare with the answer. Locate the first point where an experienced reader silently supplies missing knowledge. Teach it there.

## 2. Technical editor

Recreate the reader's state. Check every experiment, failure, caption, unit, diagram, API contract and reference against evidence. Separate a guarantee from an observation. Confirm temporary edits are retired, demonstrations stay out of the product, and the final code still matches. Inspect tests for false confidence. A type check alone says little about an algorithm. For filtered tests confirm the intended names and counts actually ran. A zero exit status with zero matching tests is an unverified claim.

## 3. Developmental editor

Read just the opening, transitions and ending. Does each finding cause the next question? Can the reader explain why the final design is worth its cost? Remove repeated scaffolding. If one section needs several unrelated discoveries, split at a runnable boundary. Ask for a prediction in another setting. Verify that the answer follows from the lesson.

Keep a short entry in `notes/progress.md` with the largest gap found, how it was addressed, the transfer question and any unverified claims. If something remains unresolved, report it. Never award a quality score based on word counts.
