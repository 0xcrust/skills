# How to explain the real implementation

## Decide what deserves a detour

Ask what an experienced maintainer knows silently when reading the decisive line. Teach the missing premise before asking a newcomer to evaluate the line. Spend pages on a one-line decision if it carries the chapter. For connecting code, explain what information crosses the boundary, what is transformed or lost and who handles failure. Apply the relevant questions below together as the argument develops.

**Domain knowledge.** Who needs the result? What counts as success in their world? What are the units, limits, assumptions and failure modes? Distinguish similar concepts using a case where they give different answers. For instance, a peer can advertise a chunk it no longer holds. Availability is a claim until the transfer succeeds. Even successful transport leaves the contents to be checked. Show which boundary establishes each fact.

**Algorithms.** Give the input, output and objective. Solve the smallest interesting instance by hand. Compare two candidates on the same data. Trace how each step changes state, including ties and empty or invalid inputs where relevant. State what must remain true and explain why each transition preserves it. Distinguish a heuristic from an optimality guarantee. When cost matters, define the variables, count the dominant operations and check the actual data structure before giving a complexity bound. A name such as “rarest first” explains very little on its own.

**Representation and language.** Explain why the program keeps this particular information and what would become impossible if one field disappeared. Translate a difficult signature into the obligations of caller and callee. Explain ownership, lifetime, dispatch or error propagation where it affects the outcome. Follow concrete values through the branch a novice is most likely to misunderstand. Skip line-by-line translations of obvious syntax.

**Libraries and runtimes.** Start from the problem the library solves. Identify the exact package, version and operation in use. Read the corresponding documentation or dependency source. Explain inputs, return value, lifecycle, relevant default or configuration, errors and what the caller still has to do. Show where control goes next, particularly across awaits, callbacks and retries. Separate documented guarantees from observed behavior. Compare a plausible alternative if it changes the decision. Avoid dependency catalogs and unsupported claims about why maintainers chose a package.

**Architecture.** Trace a single action through the actual boundaries. Mark who owns mutable state, when work becomes visible and where errors travel. Draw arrows with verbs and name the data crossing each one. Walk one arrow in prose. Reuse the drawing when the next layer changes what the reader can see.

## Give ordinary code its due

Configuration often contains a design decision. Follow one setting from its external name through parsing, validation and fallback to the operation it changes. Compare an absent value, an explicit value and a malformed value. If two layers disagree about the default, explain the observed precedence. A table can collect the other settings once readers know how to interpret the columns.

Read a test as an argument. Identify the guarantee it protects, why the fixture has this particular shape and which plausible bug the assertion exposes. Name what it leaves untested. Group closely related cases and explain the boundary each adds. Follow integration fixtures into the components they exercise.

For a build script or deployment workflow, trace inputs to artifacts and identify assumptions the application makes about them. Explain what breaks if a step is skipped, which settings apply only during development and how the result reaches a user. Apply the same care to initialization and cleanup as to the main algorithm.

## Turn a source reference into a reading task

Prefer a short visit to the real file at the moment the reader has a reason to go there. Use the repository's own conventions. For a hosted snapshot verify the remote, commit, path and lines before constructing a stable link. Include the file and symbol in the visible text. Never invent a repository URL, expose a private remote or assume uncommitted changes exist online. For a local snapshot give the relative path, symbol and a distinctive search expression. Record the version or snapshot identity once in the introduction. Line numbers alone are fragile.

A useful visit has a destination and a question. For example, “Open `src/net.rs` at `handle_swarm_event`. Find both calls to `pending.remove`. Which outcome can clear a request without delivering any bytes?” Allow a pause. Then explain the answer and point to the next relevant consumer. A paragraph of prose should still make sense to someone reading offline.

Quote a contiguous passage exactly, allowing common indentation to be removed. Verify it against the stated version. Put the source pointer beside the excerpt. Label a simplified model before showing it, say which detail it leaves out and immediately relate it to real identifiers. Prefer a small table of values over pseudocode when the main challenge is state. Do not present a fragment as a standalone program.

## Check the result

Try a cold reading of the hardest section. If a paragraph could surround any function, replace it with the missing causal step. If an exercise is answerable by repeating a definition, change the input. If a figure requires a new term, explain it before the figure. If the only account of the algorithm lives in a linked file, bring the reasoning into the chapter. If the chapter could have been written without opening the repository, bring in a specific implementation choice, its consequences and verifiable evidence.

In a reader trial give the reviewer the chapter and the original source. Ask for a prediction on fresh data, the exact branch supporting it, and one change that would invalidate the prediction. Record any knowledge they had to supply. A successful trial ends with understanding, even if the reader wrote no code.

## Illustrations that do work

Choose the drawing by asking what the reader would have to keep in working memory. Use the book's existing renderer and provide a legible text equivalent. Simple labeled text diagrams are fine.

| If the hard part is… | Show… |
|---|---|
| A protocol exchange | A sequence diagram with participants, messages and the failed exchange |
| A data structure | A layout distinguishing owned storage, references and logical relationships |
| An algorithm | Successive states for the same input, with the deciding comparison visible |
| Concurrency | A timeline identifying waiting, progress and the point where order matters |
| Architecture | A component diagram with labeled data flow and ownership boundaries |
| A binary format | A byte layout with offsets, widths, units and byte order |
| Distributed failure | A before, failure and recovery sequence showing what each participant knows |

Ask the motivating question before the figure. Give it a caption that states the finding. Walk through a particular row, arrow or byte range and explain the consequence in prose. Keep labels consistent with the text and actual code. Revisit a familiar figure when a new layer changes it. Verify values, units and ordering. Mark hypothetical schedules and distinguish logical order from elapsed time. Check legibility in the rendered book when possible.

## Recurring editorial features

Choose only features that improve the passage. Give them descriptive titles and a consistent visual treatment. Keep essential reasoning in the chapter body.

- **Under the hood** can open a library abstraction to reveal a mechanism the reader can inspect.
- **Design notes** compare credible alternatives under one workload and explain when the recommendation would change.
- **Historical context** explains a constraint that still affects the code. Verify it with a primary source and distinguish project history from an illustrative reconstruction.
- **Common misconceptions** give a tempting prediction, the smallest counterexample and a repaired explanation.
- **Worked examples** carry concrete values through each consequential step and check the result independently.
- **Challenges** change one assumption. Offer a hint or a reasoned solution after the prompt. For open problems explain how to judge competing answers.
- **Further reading** points to a specific chapter, paper, specification or versioned API section. Tell readers which question each source can help them pursue.

## Four editorial readings

Review the rendered chapter outside the planning notes. A fresh reviewer should get the reader profile, preceding context, chapter and relevant source without the author's intended answers. The four perspectives can be applied by one reviewer. For each significant issue identify the exact passage, what the reader cannot infer, the revision and how it was checked.

1. **Beginner.** Cover the excerpt. Explain the chapter's aim, work the example and predict the next state. Find the first unexplained term or hidden prerequisite. Supply it before the reader needs it.
2. **Experienced engineer.** Challenge the strongest claim. Try a boundary input, check the algorithm and cost model, inspect dependency guarantees, redo calculations and give the alternative design a fair hearing. Flag unsupported certainty.
3. **Maintainer.** Reopen the stated source revision. Trace the happy path and a failure across callers. Verify excerpts, settings, tests, symbols, links and assertions about intent. Compare the actual explanation with the responsibilities assigned in the coverage map.
4. **Book editor.** Read the whole chapter for momentum, voice and pacing, including the transitions to neighboring chapters. Find the weakest middle passage. Does each detour pay off? Does each illustration teach something? Replace formulaic introductions and repetitive summaries with a stronger narrative connection.

Repeat affected readings after revision. Keep private review notes short. Report outstanding uncertainty honestly. A clean technical review cannot compensate for a chapter that leaves the reader unable to explain the design.
