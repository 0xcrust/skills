# Writing the chapters

## Plain language

- Describe what a thing does, then name it: "a queue that makes the sender wait when it is full: a *bounded channel*".
- One name per thing for the whole book. Do not swap in synonyms.
- Introduce one new term at a time. Expand acronyms on first use.
- When an idea returns in a later chapter, remind the reader in one line instead of only pointing back.
- Open each section and paragraph with its point. Headings say what the reader will get.
- Prefer active voice and concrete nouns. Cut "simply", "just", "obviously" and "easy", and any sentence that only announces the next one.
- State prerequisites and caveats before the reader runs into them.
- Back strong claims ("faster", "safer") with a measurement, a test or a source, or mark them as your judgement.

## Concept ledger

For long books, track unfamiliar concepts and their first chapter in the working plan. Refer back briefly when a later chapter relies on them. Skip entries for assumed knowledge.

## Explaining code

Weak, because it restates the code:

> We create a bounded channel with capacity 64 and spawn a task that receives from it.

Strong, because it gives the reason and the consequence:

> The reader must not stall while a block is being written to the database, so writing moves to its own task. The channel between them is bounded: if the database falls behind, `send` waits and the reader slows down, where an unbounded channel would grow until the process ran out of memory.

## Chapter shape

1. **Where we are.** Connect the previous result to the next goal in one or two sentences. Link back to the contents.
2. **The gap.** Start with the reader’s use case. When a previous version exists, demonstrate its limitation with a run or failing test. Say how closing it serves the finished program, then list what the reader will be able to do by the end.
3. **The design.** Trace one concrete input through the changing functions or data structures. At a consequential choice, explain what must stay true, what could break and the cost of a plausible alternative.
4. **The code**, in small steps (roughly 10 to 60 lines). Before each, what it is for; after it, how it works where that is not obvious. Tests arrive with the behaviour they test.
5. **Run it.** The command, the output, and what the output shows, including a failure case where one matters.
6. **What this does not handle**, why, and which chapter does. If the finished codebase never does, say so.
7. **Check yourself.** Two to four questions answerable from this chapter alone, each answer inside `<details>`. If you cannot write the answer from the text, the text is missing something.
8. **References.** Cite relevant versioned documentation, specifications or papers where a claim depends on them. Verify that the source supports the claim. For project-specific behaviour, point to a file and symbol or test the reader now has. Close with the next gap and link, or demonstrate the finished project in the final chapter.

## Real output only

- Every output, error message and test count comes from running the replayed tree at that point in the book. Never type one from memory.
- To show an intermediate failure, recreate exactly the code the reader has at that moment in a scratch copy, run it and save the output under `notes/captures/`.
- Check how a library or protocol behaves in its documentation or source before explaining it.
- Put commands and output in separate blocks, with no `$` prompt. Say when output is trimmed.
- If something needs hardware, credentials or a service you lack, say the output is not verified. Describe the expected behaviour separately from observed results. Never fabricate a transcript.

## Editing pass

After drafting, read once only to edit: does each heading help someone scan, are terms and identifiers exact and consistent, does every example earn its length, can the stated reader follow the first paragraph without outside context?
