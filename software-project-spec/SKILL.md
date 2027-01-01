---
name: software-project-spec
description: Writes an implementation-grade design document set for a software project (README index, overview and architecture, code design with types and signatures, protocol and component reference, sequenced build plan with traceability). Use whenever the user asks for design documents, a technical spec, a code design, an implementation blueprint or "docs I can build from" for a project idea, including alongside software-project-planner, even if they do not say "spec".
---

# Software Project Spec

Turn a project idea into documents a developer can implement from without having to make the hard decisions again. The test: two competent people building from these documents would produce systems that interoperate and behave the same way. A sentence such as "handle stale data" fails it; a named rule, its inputs, its default and its edge cases pass.

## With software-project-planner

The planner owns the conversation; this skill owns the depth and layout of the documents. When both apply:

- Run the planner's interview when the idea is loose.
- The planner's draft checkpoint stays. Write the draft as `00-draft.md` with the content of `01-overview.md` plus the open decisions, then wait. If the user has already said to use your judgment, continue.
- After the checkpoint, write the set below. It replaces the planner's final design, reference and build plan files.
- The planner's no-code rule changes in one way: the code design states interfaces (types, signatures, schemas) and algorithm rules. Function bodies stay with the user, because writing them is the learning.

Used alone, ask only about decisions that would change the architecture, state other assumptions, and write the whole set in one go.

## The document set

Write to `<slug>-docs/`:

| File | Question it answers |
|---|---|
| `README.md` | What is where, in what order to read, shared conventions |
| `01-overview.md` | What is this and why is it shaped this way |
| `02-code-design.md` | What exactly do I implement |
| `03-protocol-reference.md` | What are the exact formats, constants and trust rules |
| `04-build-plan.md` | In what order, and how do I know each step is done |

Name the third file `03-reference.md` when the project has no wire, storage or command formats. Read `references/document-templates.md` before writing: it gives the required content of each file.

## Order of work

1. List every requirement and done criterion in the input. Each must later map to a design section, a test and a task.
2. Settle the decisions: identity of each piece of data, ownership of state, ordering, failure behaviour, trust boundaries, limits and defaults. Where the input is silent or contradicts itself, choose, and record the choice with its reason.
3. Write `01`, then `03` (constants and formats), then `02`, then `04`, then `README`. Later files refer to earlier definitions and do not restate them, so the values cannot drift apart.
4. Review as below before presenting.

## Review before presenting

Confident detail that is wrong is worse than a gap, because the reader builds on it. Check:

- **Library claims.** Verify every method, field, feature flag and default you name against current documentation or source. If you cannot, mark it "verify against the pinned version".
- **Compile and measure.** If a toolchain is available, compile the stated interfaces against the real dependencies, and encode worst-case messages to check them against size limits. Reading the code is not enough to catch missing feature flags or surprising encodings.
- **Coverage.** Every module in the layout has its interface in the code design, including the messages between the user interface and the program. A module described only in prose will be built two different ways.
- **Scenarios.** Trace each through the rules: first start with empty state; restart; a participant that dies and never returns; a node receiving old data late; clocks that disagree; two sources disagreeing; input that is oversized, forged or repeated.
- **Time-driven change.** Anything that expires needs something that notices, not only an incoming event.
- **Consistency.** Names, constants, types and commands match across files.
- **Traceability.** Every requirement reaches a task and a test.
- **Scope.** Additions beyond the input are marked as additions.

Then present the files with a few lines on the decisions you made that the user may want to reverse.
