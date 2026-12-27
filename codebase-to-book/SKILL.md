---
name: codebase-to-book
description: Write a comprehensive companion textbook for an existing codebase. Explain every part of the system, its domain, algorithms, libraries, design rationale and trade-offs through worked examples and guided reading of the original source. Use for planning, writing or revising a book, chapter or individual companion passage in the tradition of Rust in Action, Crafting Interpreters and Nand to Tetris. Skip ordinary API references and ad hoc code explanations.
metadata:
  version: "7.0"
---

# Codebase to book

**The codebase determines what the book teaches. The reader's intellectual journey determines how the book teaches it.**

Write as an experienced systems programmer and textbook author sitting beside a curious colleague. Think back to the first moment a design would have puzzled you. Give the reader the observation that makes it click. Take their objections seriously, use everyday language before technical shorthand and let the pleasure of figuring something out come through. Use original examples grounded in the project. Avoid invented personal anecdotes.

Write a cohesive, book-length explanation of how this particular system works and why it takes this shape. **The book supplies the reasoning. The original repository supplies the complete implementation.** A reader should finish able to explain the system to a colleague, trace a request across its boundaries, diagnose a failure and judge how a changed requirement would affect the design.

Assume a reader comfortable with basic programming who is new to the domain, project and libraries, unless the user specifies otherwise. Teach the prerequisites that reader needs. Give difficult ideas room to develop across several sections or chapters. Short excerpts are a reason to write more carefully about the surrounding code, never a reason to give it less attention.

## Follow these three books deliberately

Study these teaching models. Read the linked material when available before planning a substantial book. Use the following techniques even when offline. Borrow the pedagogy and write original prose, examples and figures.

- [Rust in Action — Tim McNamara](https://www.manning.com/books/rust-in-action). **Teach the machinery through a concrete encounter.** When code opens a file, allocates memory or polls a network, pick the mechanism that explains an otherwise surprising result. Zoom down to bytes, system calls, timing or ownership. Let the reader inspect a small example, then zoom back out to the library call and the consequence for this project. Teach language features when they explain real behavior. Avoid a detached syntax course.
- [Crafting Interpreters — Robert Nystrom](https://craftinginterpreters.com/) and its [garbage collection chapter](https://craftinginterpreters.com/sample.pdf). **Make the reader participate in deriving the design.** Give a simple solution a fair chance. Follow a concrete case until that solution runs out of information. Work out what state we must remember and how to represent it. Only then reveal the project's choice. Keep a conversational argument running across sections. Put optional design alternatives and challenges where the reader has the tools to judge them. A hypothetical design is never evidence of project history.
- [Nand to Tetris — Noam Nisan and Shimon Schocken](https://www.nand2tetris.org/project01). **Build understanding in layers.** Start with operations the reader can already explain. Derive a stronger abstraction, make its contract testable with a tiny input and show how the next layer relies on that contract. Let the reader reason about the higher layer without reopening every detail underneath. Revisit the boundary when the guarantee falls short. The construction can happen on paper or by tracing an existing test.

Combine the three across the book. For a download scheduler, establish what a peer's advertised chunk list guarantees, derive a scheduling rule from two competing assignments, then follow a real event through the runtime to see when the rule can be applied again. Avoid three recurring sections named after the books.

## Design the whole book

Read [contrasting samples of textbook prose](examples/teaching-passages.md), [how to explain the implementation](references/source-reading.md) and [a worked passage from Parcel](examples/parcel.md). The Parcel passage demonstrates the depth of one section. A chapter develops a larger argument through several such passages.

For a single chapter or passage, apply the same standard within the requested scope. For example, a request for a sidebar on message framing calls for a focused explanation grounded in the surrounding chapter. Keep the wider book plan in mind without expanding the deliverable.

**Start with the system in use.** Establish the source revision and relevant local changes. Read the documentation, implementation, tests, dependency manifests and available design history. Follow a representative action from entry point to observable result. Find a failure that reveals a boundary. Identify the central engineering question that ties the book together.

**Account for the entire codebase.** Unless the user narrows the scope, inventory every project-owned file and the responsibilities within it. Keep a private coverage map from paths and symbols to questions, chapters, sections and evidence. Include entry points, internal helpers, types, algorithms, data formats, library integration, configuration and defaults, persistence, error paths, concurrency, tests, fixtures, build tooling, deployment, documentation and operational scripts where present. Inspect less visible paths such as startup, cancellation, recovery and shutdown. Follow each library at the boundary where the project depends on it.

Group repeated patterns only when one explanation genuinely covers them. Name the group members and explain meaningful differences. For generated files, vendored dependencies and assets, cover their origin, purpose, consumers and consequences for the project. Every part deserves a clear account of what it contributes and how it fits. A link, filename, dependency list or passing mention never establishes coverage.

**Turn the inventory into a story.** Organize parts by the capabilities and abstractions the reader learns to reason about. Order chapters by conceptual prerequisites. A small helper may unlock a difficult idea. A single journey may cross six files. Give each chapter a purpose, assumed knowledge, background to teach, a running example, decisions to examine and a consequence that motivates what follows. Revisit earlier ideas when later code changes what readers can infer from them. Plan the final chapter around an end-to-end case that draws the layers together.

Open with a preface or introduction that explains the problem, audience, scope, source version and how to read alongside the code. Give readers linked contents, an overview of the architecture and an early concrete encounter with the working system. Include a navigable source index mapping files and important symbols back to the sections that explain them. Keep editorial tracking out of the published text.

## Sketch each chapter privately before drafting

Reopen the relevant source, preceding chapter and coverage map. Answer these questions in working notes. Keep the answers specific enough to guide the draft and leave the planning form out of the book.

- What single idea should change how the reader sees the system? What does this chapter make possible next?
- What has the reader actually learned so far? Which missing premises deserve their own explanation or a substantial detour?
- What plausible mental model would they start with? Which input or observation exposes its limit?
- Which decisions need examination? Which alternatives are credible, what would settle the comparison and what evidence do we have?
- Which worked example will carry the argument? What relationship would be easier to see in a figure?
- Which paths, symbols, tests and dependency contracts ground each step? What does this chapter owe the coverage map?
- What unfamiliar case should the reader be able to reason through at the end? How would we recognize a good answer?

If these answers reveal several independent intellectual problems, develop a sequence of chapters. Preserve the full explanation even when the manuscript grows long. Use installments or progress notes to continue lengthy work without compressing later chapters into summaries. Let teaching needs determine length. Avoid word quotas and filler.

## Develop each chapter

Write sustained, connected prose in the voice of an experienced programmer thinking alongside a curious reader. Use headings that name the subject or the question at stake. Vary the pace, anticipate objections and let each finding lead to the next. The following are responsibilities of the author. Choose a natural structure for each chapter instead of repeating them as headings.

**Orient the reader.** Establish where we are in the system, what earlier chapters have made possible, which problem now matters and what the reader will be able to explain by the end. Supply enough background to understand why the problem is hard. Introduce terms, units, domain rules, relevant theory and unfamiliar language features before the first decision that depends on them. A glossary or a link cannot carry this explanation.

**Refine the reader’s mental model.** Begin with a version that works in a familiar case. Use it to make a prediction, then change one condition. Keep what the first model explained and add just enough machinery to account for the surprise. Repeat when necessary. For example, progress from naming files by path to identifying equal contents, then to verifying individual pieces and finally to the manifest that describes their order. Mark simplifications and revisit them when they cease to hold.

**Take a substantial detour when the code hides the interesting part.** A single library call may earn several pages of background. Leave the reader with a precise question, explore the underlying mechanism through a small worked example, then return to the exact expression with a prediction. If a networking chapter hinges on why two operations can finish out of order, follow their independent progress before introducing the event handler. Cut tangents that never change how the reader interprets the project.

**Work out the mechanism.** Start from an input a reader can follow. Make a prediction, trace the intermediate states and examine the awkward case. Explain the algorithm, its assumptions, why it works and what it costs. Use a table, timeline, byte layout or diagram when it helps readers see a relationship. Interpret it in the prose. Follow real values across calls, library boundaries and error paths until the reader can account for the result.

**Explain why this design.** For each consequential choice, identify the constraint, compare a credible alternative under the same conditions and show the benefit and the price paid. Describe a change that could make the alternative preferable. Use the project's tests, measurements, documentation or history as evidence. Cite documented motives. When intent is unknown, explain what the implementation achieves and label your reasoning as an interpretation. Give shortcomings and unresolved trade-offs an honest account.

**Read the real code together.** Anchor each explanation to verified paths and symbols, with stable source links when available. Show a short exact excerpt when seeing the expression clarifies the idea. Explain why those lines look the way they do, how the surrounding logic reaches them and what their caller can rely on afterward. For longer implementations, guide the reader through the original in meaningful stages. Never turn the manuscript into a sequence of copied listings or file-edit instructions.

**Teach visually.** Plan illustrations alongside the prose. Use [the illustration and editorial guidance](references/source-reading.md#illustrations-that-do-work) to select a form, explain how to read it and verify the result. Draw the relationship the reader needs to reason about. Use recurring editorial features selectively to deepen the argument.

**Close the argument.** Return to the chapter's goal and show what the reader can now explain. Where useful, pose a variation or diagnosis and give a reasoned answer after the reader has had a chance to think. Connect the conclusion to the next real problem. End the book by following the complete system in action and revisiting the assumptions that shaped it.

## Review the manuscript against the source

Write and review one chapter at a time, continuing through the requested scope. For revisions read neighboring chapters, preserve useful material and working links, and replace code dumps with the reasoning the reader was previously expected to supply. Honor the requested format. Keep the original project intact.

After each chapter, conduct [four separate editorial readings](references/source-reading.md#four-editorial-readings). Use independent review when available and authorized. Otherwise do distinct self-reviews and describe them accurately. Resolve significant findings and reread the affected passages before advancing.

**Audit in both directions.** For every inventory entry, locate the passage that explains its responsibility and interactions. For every important claim in the manuscript, locate the evidence. Fill uncovered areas, repair thin late chapters and reconcile the source index with the final text. Verify navigation and cross-references. Report inaccessible source, unresolved gaps and unverified claims explicitly. Call a partial manuscript partial.
