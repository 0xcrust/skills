# Teaching an entry-level developer

Write like a colleague sitting beside the reader. Their goal is to make the next decision themselves. Use the project's own inputs, names and failure modes. Follow the [worked example](format.md#worked-example) for the relationship between prose and listings.

## Give the reader a problem they can solve on paper

Open with what the reader can already do and the first concrete case where that falls short. Show a short path through the program, marking what already works, what changes here and what still has to wait. State what the reader will be able to do by the end. Keep this promise small enough to demonstrate.

Before presenting the implementation, work through one realistic input by hand. For a service, inspect a real request and reply. For an algorithm, trace a few values. For a UI, follow the user's actions and visible state. Let the reader see the rule emerge. Keep that same input through the implementation, test and final run.

For example, instead of opening with “validate the shape of a chunk map”, teach this reasoning:

> Imagine a file arrives in four pieces. We number them starting at zero, so the last piece is number three. Your neighbour offers pieces 0, 2 and 2. How many different pieces can you actually download?
>
> Only two. The second mention of piece 2 adds nothing. We call the list of pieces a peer offers a *chunk map*. Our program requires the numbers to rise at every step. That rule lets us detect duplicates while remembering only the previous number.
>
> Start with 0. There is no previous number yet, so we keep 0 for the next comparison. The first 2 is greater than 0, so we keep 2. The next 2 equals the number we kept. This is where we reject the list. If we checked only for smaller numbers, the duplicate would slip through.
>
> Now try 0, 2, 4. Every number is larger than the last. Why must we still reject it?

Answer the question before revealing the corresponding check. Four pieces give us four valid positions, 0 through 3. The count itself is already out of range. This motivates two distinct comparisons. Explain that a plausible list still says nothing about whether the peer has the promised data.

## Take a short detour when the project hides the idea

If unfamiliar machinery obscures the principle, leave the project briefly. Isolate one variable in a tiny independent experiment. Ask readers to predict a result, run it, interpret a surprise and name the rule. Mark scratch work visibly, give exact run instructions, and return to the project by identifying which line or design decision the experiment now explains. Never introduce a large second project.

Give a plausible simpler solution a fair trial. Find the smallest counterexample, change one thing and compare the outcomes. Preserve the earlier behaviour with a test. If the prototype belongs to the reader's project, mark its edits and removal for replay. If it lives only in scratch space, leave it unmarked and verify it separately. Distinguish a teaching reconstruction from actual development history.

## Teach one change at a time

Use headings that answer a reader's question. A file can take many steps. Repeat this sequence inside each chapter, with natural transitions instead of boilerplate labels.

1. **Motivate.** State what fails or is missing, who needs the result and what the next piece receives and returns. Connect it to the running example. Explain the simplest plausible alternative and its consequence when there is a meaningful choice.
2. **Prepare.** Describe unfamiliar ideas in ordinary words before naming them. Explain new syntax, types, library calls and tool flags at first use. For example, explain why the first item has no predecessor before introducing an optional value. Expand acronyms and use one stable name per idea. Link back briefly on reuse.
3. **Build.** Give the exact file, operation and insertion point. Show one idea, usually 5–15 lines. Use a small initial version and precise edits when the final function is large. Keep intermediate states honest about what can run. Preserve the source's comments and put extra teaching notes in prose so the finished files still match. After several edits remind readers of the file's current order.
4. **Walk through it.** Immediately after the listing, follow the example through the actual identifiers. Explain what changes, what stays true and why each unfamiliar expression is written that way. Trace a branch the happy path misses. Avoid narrating every obvious assignment. Comments and a one-sentence summary cannot substitute for this explanation.
5. **Let the reader check.** Ask for a prediction, then demonstrate the result and explain why it follows. At runnable boundaries give a command, working directory, success signal and a useful diagnosis for a likely mistake. If the step cannot run yet, show the intermediate state on paper and say when it will run.

Apply this to setup, configuration and tests too. Explain why a dependency enters now. For a test, show the starting state, the action, the expected result and the specific bug the assertion would catch. Explain a design principle where the code demonstrates its value. Distinguish evidence from an inferred rationale.

## Move from demonstration to practice

Check the concept record before assigning work. On first encounter show the full solution and explain it. When a familiar pattern returns, give a **Your turn** task before revealing the answer. Specify the path, location, signature, constraints, example input and expected outcome. Teach any new ingredient first. Give a hint that points to an earlier step.

Always follow the task with the complete marked solution and explain how to compare it with the reader's attempt. For a source-faithful checkpoint, tell readers to compare and replace their practice version with the printed solution if it differs. Keep one copy. Use a prediction or debugging task when typing would be repetitive. Never defer required code to an exercise.

## Close the loop

Run the example from the opening. Interpret the result, show a relevant failure and explain how to recover. State what remains unsupported and whether a later chapter addresses it. Include two or three questions that require tracing, changing or diagnosing the program. Give reasoned answers in separate Markdown details sections. End with the next unresolved problem and chapter link, or demonstrate the complete project at the end.

Capture commands and results from the reconstructed state for that exact step. Keep commands free of prompt characters and put output in a separate block. Label omissions and variable values. Save useful captures in `notes/captures/` after removing sensitive data. If a run is unavailable, describe the expected behaviour explicitly without inventing a transcript. Verify library claims against the relevant version of official documentation or source. Cite it near the decision and explain the relevant point in the book.

## Review before advancing

The read-only `scripts/teaching.py` checks the standard replay format. Its advisory thresholds are at least ten prose words per nonblank listing line across a chapter, more prose words than whitespace-separated listing tokens, and at most 25 nonblank lines per fence. It flags thin transitions before and after changes. An edit pair is one change. Both sides take space on the page. Headings, inline code, fenced output and code comments earn no prose credit.

Warnings are advisory by default. Use `--strict` to return a failure status for warnings during automated checks. Malformed fences always fail. A chapter can pass while teaching poorly. Inspect unmarked examples, output, diagrams and chapters without marked code manually. If a genuinely indivisible listing exceeds the limit, explain the exception and walk through it in smaller parts. Report any outstanding flags.

- Hide the code. Can a beginner explain the problem, work the example and outline the next change from the preceding text? Add the missing reasoning where the reader first needs it.
- Reveal the code. Can they trace actual values, explain unfamiliar syntax and predict what breaks if a key condition changes? If a section only paraphrases identifiers, rewrite it.
- Follow the visible instructions without the source. Can they reconstruct the files, recognise success and diagnose a plausible mistake? Verify every answer follows from material already taught.
- Cut filler, repeated introductions and jargon. Use the space for the hardest decision. Never shorten the walkthrough to fit an arbitrary chapter count.

## Let readers investigate

Choose the technique that answers the question at hand. Vary these across the book. Keep the story moving when an experiment or aside adds no new evidence.

**Debugging.** Include a real investigation where two plausible causes could explain a symptom. In a disposable copy, reproduce it, shrink the input, and ask what observation would distinguish the causes. Inspect the first intermediate value where the result diverges. Change one thing, rerun the same input, then check a neighbouring case. Show the regression test that would have caught the mistake. Label a deliberately introduced fault. Keep it and any extra test outside the reconstructed project unless the source actually contains them. Explain pre-existing defects without quietly fixing the target.

**Reading documentation.** When correctness depends on an unfamiliar API, let readers find the relevant guarantee for themselves. Name the question first. Link to the version used and walk through the signature, inputs, return value, error cases and the one clause that decides the design. Identify something the contract leaves unspecified. Test a prediction, then point to the exact branch that relies on the guarantee. One successful run cannot establish a universal promise.

**Design notes.** At a consequential fork, compare two credible designs under the same workload. State the constraint, the cost paid by the chosen design, and a change that would make the other choice preferable. A short table helps when several costs interact. Distinguish evidence in the repository from teaching hypotheses. Avoid attributing motives without evidence.

**History.** Include it only when a verified detail explains a constraint readers can still observe, such as compatibility with an older on-disk format. Link the original specification, issue or release note, then return to the exact bytes or decision affected. Leave out unsupported origin stories.
