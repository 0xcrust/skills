---
name: codebase-to-book
description: Write, continue or revise a project-based technical textbook that teaches entry-level developers to rebuild a repository from scratch. Use for build-along tutorials, next-chapter requests and expanding code-heavy chapters into guided lessons with complete runnable code. Skip ordinary repository tours, API references, and short explanations.
metadata:
  version: "3.0"
---

# Codebase to book

Aim for independence. By the end, readers should be able to diagnose a failure and make a new design decision without seeing the answer first. Teach two things together. Readers learn to build this particular project and to reason about an engineering problem they will meet again elsewhere. Plan the route around discoveries the reader needs to make. Use the source as the destination.

A reader starting in an empty directory should be able to build the agreed project using only the rendered chapters and explicitly supplied supporting files. Write an explanation-led book. The reader should be able to describe the solution before typing it and diagnose a mistake afterwards. Give explanation more space than code in every build chapter. Passing replay alone is insufficient.

**Work one chapter at a time.** For a whole book, finish the teaching review and code checks before drafting the next chapter. If the source has pre-existing test failures, verify an appropriate working subset and document the baseline failures separately. For interactive learning or a single chapter request, stop after that chapter so the reader can try it. When revising an existing book, read the previous ending and next opening, audit the requested chapters first, and preserve the resulting program and existing links. The teaching sequence need not match commit history.

## 1. Establish the target

Use the user's stated audience, scope and destination. Otherwise default to an entry-level developer who understands variables, conditions, loops and functions but is new to the toolchain, advanced syntax, libraries and domain, the whole repository, and a separate Markdown book folder. State assumptions. Ask only when the answer materially changes the work, such as choosing between independent products in a monorepo. Never silently shorten the scope.

- Preserve the original. Freeze the intended revision in a separate, clean snapshot before building. Record the revision, relevant local changes, prerequisites and tool versions in the introduction. Include required untracked inputs deliberately. Keep book output outside the snapshot.
- Inspect setup scripts and checks before running them. Replay executes shell commands with local permissions. For untrusted code, obtain authorization or use an appropriate isolated environment. Never publish secrets or private data, including in captures. Substitute safe examples and disclose any resulting differences.
- Run the baseline build and tests on a disposable copy. Record what passed, what already failed, and what requires unavailable services. Keep writing and verifying independent parts if blocked. Never claim an unrun check passed.

## 2. Plan two connected curricula

Use [the curriculum guide](references/curriculum.md) to plan both the software and the reader's growing independence. Work backwards from the first recognisable use of the product. Demonstrate a small end-to-end version early, then revisit the same input as the real components replace the temporary ones.

Trace a representative input from entry point to observable result through the actual source and tests. Read relevant project docs and history for intent. Separate documented reasons from your own interpretation. Never invent author motives.

Plan backwards from that result. Start chapter 1 with the smallest useful path, then add one capability or resolve one observable limitation at a time. Introduce tests, configuration and dependencies when first needed. Split chapters at meaningful checkpoints. A library can demonstrate a passing example, a service can use a local request, and a UI can show an interaction with an observable result.

Keep a compact working plan in `notes/map.md` for substantial projects. For small revisions check these dependencies against the existing text.

- Pair each chapter’s central engineering question with an observable capability, a transferable principle and an input that exposes the problem. Record files changed and a check with its success condition.
- Map prerequisite concepts separately from file dependencies. Mark where each is assumed, demonstrated, practised and applied independently. Repair missing prerequisites before drafting. Plan cumulative challenges at natural integration points.
- Budget by teaching effort. If the plan needs hundreds of lines to introduce several ideas, split it into smaller runnable milestones before drafting. For example, teach the shape of messages and validate sample data locally before introducing a network connection.
- Account for every target file. Track where it first appears and reaches its final form. Assign every temporary stub or simplification a removal chapter. Include tests, migrations, build scripts and handwritten configuration.
- Reserve verbatim copies for supporting material such as lockfiles, binary assets, generated files and licences. Supply these in a companion folder with the same relative paths or give exact retrieval steps tied to the snapshot. Never hide implementation or tests behind a copy, generator or checkout.

Publish a linked table of contents in `00-introduction.md` with what readers will build, the starting setup and how to use the listings. Continue into the chapters unless the user asked for outline approval.

## 3. Write and verify each chapter

Before drafting, read [the voice guide](references/authorial-voice.md), [teaching guide](references/prose.md) and [replay format](references/format.md). Read [the first sample chapter](examples/01-readings.md) once for pacing and depth. For debugging, reduced guidance or integration tasks, see [the follow-up chapter](examples/02-two-stations.md). Adapt the method to the subject. Avoid reusing its wording or treating its structure as a template. Resolve `scripts/replay.py` relative to this skill's directory. Use Python 3.9 or later.

Across the book, include a verified debugging investigation, a guided reading of an API contract and a design trade-off where each illuminates a real decision. Use [the investigation guide](references/prose.md#let-readers-investigate). Reduce assistance for familiar decisions while showing every new technique in full. Give complete solutions after attempts. Avoid forcing the same devices into every chapter.

1. Reopen the relevant source, previous reconstructed files and plan. Build and check the change in scratch space. Then draft the lesson in plain language first, with the problem, worked example and decisions in order. Insert each listing only where the reader has enough information to attempt it. Follow it immediately with a walkthrough. Use the [teaching guide](references/prose.md) for every step, including tests. Label temporary code and explain its limits.
2. Verify scratch experiments independently with [the experiment procedure](references/format.md#independent-experiments). Show the exact command readers run and what proves the new behaviour works. Use the same command for replay. During drafting run `python3 /path/to/skill/scripts/replay.py BOOK_DIR --upto N --latest-only`. This reapplies all snippets through N and runs only N's check. Fix failures at their first cause. Inspect `BOOK_DIR/.replay` for the next chapter.
3. Run `python3 /path/to/skill/scripts/teaching.py BOOK_DIR/NN-slug.md`. Investigate warnings. Keep a longer listing intact when the reader needs to see the whole control flow. Explain exceptions in the review notes. Split the lesson or teach missing reasoning. Never pad prose, hide listings in unmarked fences or drop code to pass. The [teaching guide](references/prose.md) explains the checks and the required manual review.
4. Apply [the three editorial passes](references/editorial-review.md). Review rendered instructions without relying on hidden markers. Can the reader locate each change, explain a design decision, predict a failure and verify the result without opening the original source? Correct gaps before moving on. At the first meaningful checkpoint, major integrations and risky revisions, run [a reader trial](references/editorial-review.md#independent-reader-trial) using only visible material.
5. For long books update `notes/progress.md` with the last passing chapter, pending replacements, unresolved checks and next step. On resume verify the snapshot and replay through that chapter before continuing. Preserve depth in later chapters.

## 4. Finish

Recheck all experiments and captions. Run both `python3 /path/to/skill/scripts/teaching.py BOOK_DIR` and `python3 /path/to/skill/scripts/replay.py BOOK_DIR --final`. Report teaching and execution results separately. Require passing checks for every build chapter and matching file paths and bytes within the declared scope. Audit copies, overrides and exclusions against the plan. Review any unsupported file properties separately. A successful replay cannot prove the prose is actionable or the checks exercise the right behaviour.

Follow the introduction from a clean starting point. Check navigation, references, first uses of concepts, removal of temporary code, and that the last chapter demonstrates the complete user journey and runs the applicable baseline suite. Fix discrepancies and repeat affected checks.

Report reader trial scope, findings and whether the review was independent. Deliver the book location and starting link, chapter count, target revision, verification results, companion files, exclusions, assumptions and remaining limitations. If incomplete, identify the last verified checkpoint and what remains.
