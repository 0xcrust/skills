---
name: codebase-to-book
description: Turn an existing repository or component into a multi-chapter developer book or tutorial series that teaches readers to rebuild it from scratch with incremental code, explanations, and runnable checkpoints. Use for build-along requests. Skip ordinary repository tours, API references, and short explanations.
---

# Codebase to book

A reader starting in an empty directory should be able to build the agreed project using only the rendered chapters and explicitly supplied supporting files. Teach why each change matters. The teaching sequence need not match commit history.

## 1. Establish the target

Use the user's stated audience, scope and destination. Otherwise default to a developer familiar with the language basics but new to the project and domain, the whole repository, and a separate Markdown book folder. State assumptions. Ask only when the answer materially changes the work, such as choosing between independent products in a monorepo. Never silently shorten the scope.

- Preserve the original. Freeze the intended revision in a separate, clean snapshot before building. Record the revision, relevant local changes, prerequisites and tool versions in the introduction. Include required untracked inputs deliberately. Keep book output outside the snapshot.
- Inspect setup scripts and checks before running them. Replay executes shell commands with local permissions. For untrusted code, obtain authorization or use an appropriate isolated environment. Never publish secrets or private data, including in captures. Substitute safe examples and disclose any resulting differences.
- Run the baseline build and tests on a disposable copy. Record what passed, what already failed, and what requires unavailable services. Keep writing and verifying independent parts if blocked. Never claim an unrun check passed.

## 2. Design the build

Trace a representative input from entry point to observable result through the actual source and tests. Read relevant project docs and history for intent. Separate documented reasons from your own interpretation. Never invent author motives.

Plan backwards from that result. Start chapter 1 with the smallest useful path, then add one capability or resolve one observable limitation at a time. Introduce tests, configuration and dependencies when first needed. Split chapters at meaningful checkpoints. A library can demonstrate a passing example, a service can use a local request, and a UI can show an interaction with an observable result.

Keep a compact working plan in `notes/map.md` for substantial projects:

- For each chapter record the reader's goal, prerequisite concepts, files changed, and command with its success condition.
- Account for every target file. Track where it first appears and reaches its final form. Assign every temporary stub or simplification a removal chapter. Include tests, migrations, build scripts and handwritten configuration.
- Reserve verbatim copies for supporting material such as lockfiles, binary assets, generated files and licences. Supply these in a companion folder with the same relative paths or give exact retrieval steps tied to the snapshot. Never hide implementation or tests behind a copy, generator or checkout.

Publish a linked table of contents in `00-introduction.md` with what readers will build, the starting setup and how to use the listings. Continue into the chapters unless the user asked for outline approval.

## 3. Write and verify each chapter

Read [the replay format](references/format.md) and [the teaching guide](references/prose.md) before drafting. Resolve `scripts/replay.py` relative to this skill's directory. Use Python 3.9 or later.

1. Reopen the relevant source, previous reconstructed files and plan. Write the next chapter against what readers actually have. Use complete small listings or precise edits. Label temporary code and explain its limits.
2. Show the exact command readers run and what proves the new behaviour works. Use the same command for replay. During drafting run `python3 /path/to/skill/scripts/replay.py BOOK_DIR --upto N --latest-only`. This reapplies all snippets through N and runs only N's check. Fix failures at their first cause. Inspect `BOOK_DIR/.replay` for the next chapter.
3. Review rendered instructions without relying on hidden markers. Can the reader locate each change, explain a design decision, predict a failure and verify the result without opening the original source? Correct gaps before moving on.
4. For long books update `notes/progress.md` with the last passing chapter, pending replacements, unresolved checks and next step. On resume verify the snapshot and replay through that chapter before continuing. Preserve depth in later chapters.

## 4. Finish

Run `python3 /path/to/skill/scripts/replay.py BOOK_DIR --final`. Require passing checks for every build chapter and matching file paths and bytes within the declared scope. Audit copies, overrides and exclusions against the plan. Review any unsupported file properties separately. A successful replay cannot prove the prose is actionable or the checks exercise the right behaviour.

Follow the introduction from a clean starting point. Check navigation, references, first uses of concepts, removal of temporary code, and that the last chapter demonstrates the complete user journey and runs the applicable baseline suite. Fix discrepancies and repeat affected checks.

Deliver the book location and starting link, chapter count, target revision, verification results, companion files, exclusions, assumptions and remaining limitations. If incomplete, identify the last verified checkpoint and what remains.
