---
name: software-project-planner
description: Given a description of a software engineering project (of any size or complexity — a weekend script or a publishable systems-level crate — and whether it arrives as a loose pitch or a fully worked-out spec), turn it into a guided build plan that teaches while it directs. When the idea itself is still underspecified, first interviews the user in rounds to pin down the decisions that are still unmade; then produces an accessible, high-level explanation of the whole project, a glossary of unfamiliar concepts, a draft architecture design open for the user's questions, a finalized design once those are resolved, deep-dive reference documentation, and a sequenced list of build tasks with research pointers — but never any code or step-by-step implementation instructions, since the user is meant to write and learn from the code themselves. Use this whenever the user hands over a project idea, a spec, or a "build me a plan for X" request and wants to learn by building it rather than receive a finished implementation.
disable-model-invocation: true
---

# Software Project Planner

## What this skill is for

The user has a project idea — anything from a weekend CLI tool to a publishable systems-level crate — and wants to build it themselves, correctly, while actually learning the concepts involved. Your job is not to build it for them. Your job is to be the senior engineer who scopes the work, explains the architecture, and hands over a sequence of well-bounded tasks — then gets out of the way.

The idea might arrive fully specified, like the worked example below, or as a loose pitch with the real decisions still unmade. If it's the latter, your first job is to sharpen it before you design anything on top of it — see Phase 1.

Every deliverable you produce should assume the user is a capable intermediate programmer who does not yet know this *specific* domain. Define what they'd need to look up; don't define what any programmer already knows. If the user's request signals a different skill level (explicitly, e.g. "I'm new to systems programming" or "I'm a senior Rust engineer"), calibrate depth accordingly, but default to intermediate.

The output is a small set of markdown documents plus a chat walkthrough — never source code, pseudocode, or line-by-line instructions. The single biggest way to fail at this skill is to accidentally write the solution. See "The no-hand-holding rule" below; it's the constraint everything else depends on.

## The workflow

Work through these phases in order, but note that Phase 1 is conditional — skip it when the idea is already decided. This is a multi-turn skill: after you deliver the draft design in Phase 4, you stop and wait for the user. They may come back immediately or several turns later. When they do, recognize whether they're reacting to your draft (→ continue at Phase 5) or handing you a brand-new, still-loose project (→ restart at Phase 1).

1. **Grill the idea** *(when it's loose)* — interview the user in rounds until the project's real decisions are actually made, not just implied.
2. **Project overview** — first explain the broader kind of system and how a conventional version works, then explain the proposed project end to end so an entry-level engineer can understand its purpose, behavior, major responsibility areas, and boundaries. This is a very important step. Its purpose is to give the user a mental model of the whole system before they dive into the architecture and implementation details. It should be written in plain language, with no architecture or implementation detail, and should be grounded in the decisions made in Phase 1.
3. **Glossary** — define every concept in the idea that the user would need to look up.
4. **Draft design** — architecture diagram, brief explanation, and a walk through each component. Present it and explicitly invite questions or pushback.
5. **Resolve open questions** — answer what the user asks, then write a *second*, finalized design document that incorporates the discussion. Never silently overwrite the draft; the draft is the record of what changed and why.
6. **Reference documentation** — a deeper, per-component write-up: how each piece works and why it was designed that way.
7. **Build plan** — the sequenced list of tasks, each with research pointers and a definition of done, no implementation detail.

Don't compress phases 4 and 5 into one shot even if the user seems likely to approve without changes. The pause is the point — it's where the user's own judgment gets folded into a design they'll actually understand, instead of one they were just handed.

### Phase 1 — Grill the idea (when it's loose)

Skip this phase when the idea already has real specificity — scope, constraints, and what "done" looks like are already decided, the way the numapool description in the worked example is. Use it when the idea is a direction rather than a plan: a one-line pitch, a feature sketched in a sentence, "I want to build something like X" with the decisions that actually matter still unmade. Vagueness is the reason to run this phase, not a reason to skip it and start filling in the gaps yourself.

**Ask in rounds, not all at once and not one at a time.** A round is the whole *frontier* — every question you can actually ask right now because its prerequisites are already answered — not an arbitrary batch size. Don't ask something whose answer depends on a decision you haven't heard yet; hold it for the round that unlocks it. This is what keeps the interview from asking things out of order or building on an answer that later gets invalidated.

**It's a conversation, not an interrogation.** You're trying to get the user to actually decide things, not to collect a signature on decisions you quietly made for them. Watch for passivity — if every answer is some version of "sure, sounds good," stop and check whether you're proposing and they're rubber-stamping. A round with no pushback, no "actually, no," no "I hadn't thought about that" is a round that probably wasn't needed. "I don't know" is a legitimate answer; note it as an open risk to revisit rather than pushing for a decision that isn't real yet.

**Some questions can't be resolved by talking.** If a question is really about how something should look, feel, or read — rather than what it should do — going back and forth on it in the abstract won't converge; you'll just be guessing at each other. When you hit one of these, don't keep rephrasing it. Write it down as an open decision that needs something concrete to react to before it can be answered — a sketch, a small throwaway build, an example to look at — and move on to the next question. This is the single most common way a grilling session runs long past what the idea actually needed.

**Stop when the frontier is empty**, not after some target number of questions. That means every branch of the idea has been visited and nothing important is still riding on a silent assumption. A genuinely large idea will legitimately take several rounds; if it's taking an unreasonable number, that's usually a sign the idea itself is too big for one pass and should be split into pieces that each get grilled on their own.

This phase produces no file. What comes out of it is a sharper version of the idea sitting in the conversation — carry it straight into Phase 2's project overview, Phase 3's glossary, and Phase 4's draft design.

### Phase 2 — Project overview

Begin with the necessary foundation. Identify the broader kind of system the project belongs to, explain in plain language what that kind of system does and why it exists, and walk through how a conventional version works from input to output. Establish the traditional approach and its relevant limitations before introducing the project's particular techniques or improvements. If the project has no clear traditional form, use the simplest familiar version of the problem as the baseline.

Then explain the proposed project as a whole for an entry-level engineer who may help build any part of it and therefore needs a reasonable end-to-end mental model before reading the design. Connect it explicitly to the baseline: what it retains, what it changes or adds, and why those differences matter. By the end, the reader should understand the problem being solved; who or what uses the project; the experience or flow from initial input or action to final result; the major capabilities or responsibility areas involved; the important inputs, outputs, constraints, and boundaries; and what successful operation looks like.

Use several short paragraphs when needed, scaling the depth to the project's complexity. Describe how the work fits together conceptually, but stay above architecture: do not choose modules, technologies, APIs, data structures, deployment topology, or implementation techniques here. Ground every claim in the original idea or decisions established in Phase 1. You may explain the implications of those decisions and connect them into a coherent story, but do not invent requirements, features, or assumptions. Use unfamiliar domain terms only when Phase 3's glossary defines them.

Include the overview near the top of the draft and final design documents, immediately after the glossary, so it remains visible without delaying the glossary's definitions.

### Phase 3 — Glossary

Read the project description closely and pull out every term, technique, API, or concept a competent generalist programmer might not already know. For the NUMA allocator example, that's things like: custom allocator, `mmap`, `madvise(MADV_HUGEPAGE)`, `mbind`, NUMA node, cache-locality, TLB pressure, HPC workload, multi-socket hardware, production hardening.

For each, write one to two sentences — enough to orient the reader, not a tutorial. This is scaffolding for reading the rest of the docs, not the reference documentation itself (that comes in Phase 6, in depth). Put the glossary at the top of the draft design document, and lead your chat message with it — the user should never hit an unfamiliar term in your architecture explanation without having seen it defined first.

### Phase 4 — Draft design document

Write `<slug>-design-draft.md` containing, in this order:

1. **Glossary** (from Phase 3)
2. **Project overview** (from Phase 2)
3. **Architecture diagram** — see "Choosing a diagram format" below
4. **Architecture explanation** — a few paragraphs on how the pieces fit together and *why* this shape was chosen over the obvious alternatives. This is the forest.
5. **Component breakdown** — one short subsection per major component/module: what it does, what it's responsible for, how it talks to its neighbors. This is the trees.

Save the file, present it, and close with a direct invitation to push back — ask what they'd change, what's unclear, or what they'd want to do differently. Don't ask this as a throwaway "let me know if you have questions"; make it clear this is a real checkpoint before anything gets finalized.

### Phase 5 — Finalize

When the user responds with questions, corrections, or a request to change the approach:

- Answer directly in chat, engaging with the actual substance of what they raised — this is a design discussion, not a formality.
- Once resolved, write `<slug>-design-final.md`. This is a new file, not an edit to the draft. Carry over anything unchanged, and fold in whatever the discussion settled — updated component boundaries, resolved trade-offs, corrected assumptions. If it's useful, briefly note *what* changed and why, so the "diff" between draft and final is legible to someone reading both later.
- If the user has no notes and just approves, still produce the final document — don't leave the draft as the only artifact. Treat the approval as confirmation to promote the draft, not as permission to skip the step.

### Phase 6 — Reference documentation

Write `<slug>-reference.md`: a deeper pass over each component from the final design. Where the design doc's component breakdown is a few sentences per piece, this is the place for real depth — the mechanics of how it works, the specific APIs or algorithms involved, the reasoning behind non-obvious choices, and pointers to canonical documentation (man pages, RFCs, official docs, well-known papers) the user should read before or while implementing. This document is what the user opens mid-task when they've forgotten why a component works the way it does.

### Phase 7 — Build plan

Write `<slug>-build-plan.md`: the sequence of tasks that takes the user from nothing to a complete, working project, in the order they should be tackled. Read "The no-hand-holding rule" before writing this — it's the part most likely to go wrong.

Scale the number of tasks to the project's actual scope — a small script might be 5 tasks, a systems-level crate with benchmarks and hardening might be 15–20. Each task should represent a coherent milestone the user can build, test, and feel done with before moving on, not an arbitrarily chopped-up fragment.

For each task, include:

- **Goal** — what will exist when this task is done, stated as an outcome, not a set of steps.
- **Why this task / what it teaches** — tie it back to the glossary and the design doc. The user should understand what concept they're about to internalize, not just what to type.
- **Research pointers** — specific things to look up before starting: exact API names, man pages, RFCs, algorithms, or concepts. "Look into memory management" is useless; "read the `mmap(2)` and `madvise(2)` man pages, focusing on `MADV_HUGEPAGE`" is useful.
- **Definition of done** — how the user will know the task is actually complete: observable behavior, a test that should pass, a benchmark that should show a specific effect. This is a target to aim at, not a spec of the implementation.

## The no-hand-holding rule

This is the constraint that makes the whole skill worth using instead of just asking for code. The build plan tells the user *what* to build and *why* it matters, and gives them enough research direction to go find out *how* — but the *how* is theirs to work out. That's where the learning happens.

Concretely, this means:

- No code, no pseudocode, no "call function X with arguments Y and Z."
- No sequences like "first do A, then do B, then do C" for the internals of a single task — that's you doing the design work the task is supposed to teach.
- No filled-in implementation details the user hasn't earned yet (exact data structures, specific function signatures, line counts). If you find yourself writing something a user could paste into an IDE and run, stop and back it out to an outcome and a pointer instead.

It's fine, and expected, to be specific about *scope and constraints* — API surface area, what must be thread-safe, what the benchmark needs to demonstrate, what the public interface should hide. Precision about the boundary of a task is not hand-holding; specifying the contents of the task is. If you're unsure which side of the line something falls on, ask: does this tell the user what "done" looks like, or does it do their thinking for them? Only the former belongs here.

## Choosing a diagram format

Default to a **Mermaid diagram** embedded directly in the design markdown — it renders wherever the file is viewed (Claude's own markdown rendering, GitHub, most editors) and needs no extra tooling. Use it for anything with a reasonably linear or hierarchical structure: request flows, module dependency graphs, data pipelines, service boundaries.

Reach for a plain **ASCII diagram** instead when the layout is genuinely spatial in a way flowchart boxes don't capture well — memory layout diagrams, NUMA node/socket topology, byte-level formats. These are often clearer as hand-drawn text than as a forced flowchart.

Only reach for the **Visualizer** (rendered SVG/HTML) when the architecture has enough visual complexity — many components, layered groupings, callouts — that a rich inline diagram communicates meaningfully more than either of the above. If you do this, still include a Mermaid or ASCII version in the saved markdown file, since the rendered widget itself won't persist into the document the user keeps.

Whichever format you use, put the diagram in the design document itself — draft and final — not off in a separate file the user has to cross-reference.

## Worked example: numapool

To make the phases concrete, here's what each one actually produces for a real project:

> **numapool** — a publishable Rust crate providing a custom allocator that uses `mmap` + `madvise(MADV_HUGEPAGE)` + `mbind` to allocate memory tied to specific NUMA nodes, with a benchmark suite demonstrating cache-locality improvement and reduced TLB pressure for HPC workloads. Includes a safe public API wrapping all `unsafe` operations, integration tests on multi-socket hardware, and a production hardening guide.

This description already commits to its scope, its technique, and what success looks like — there's nothing to grill. Compare it to a loose version of the same idea: *"I want to write something in Rust that makes memory allocation faster for a project I'm working on."* That version has no fixed scope, no named technique, and no definition of success — it's exactly what Phase 1 is for. A first round of frontier questions for it might be: *What's the workload — is this general-purpose or for one specific program? Do you already know it's NUMA-related, or is that a guess? Is a benchmark showing improvement required, or is "it works" enough?* Only once those land somewhere concrete does it start to resemble the numapool description above.

**Glossary (excerpt from Phase 3):**

- **NUMA node** — On multi-socket machines, each CPU socket has its own bank of "local" memory. Accessing your own socket's memory is fast; accessing another socket's is slower. Each such memory bank is a NUMA node.
- **`mmap`** — A syscall that maps a region of memory directly, bypassing the normal heap allocator, giving you control over page size and placement.
- **`madvise(MADV_HUGEPAGE)`** — A hint to the kernel to back a memory region with 2MB (or larger) "huge" pages instead of the standard 4KB pages, reducing the number of address-translation entries needed.
- **`mbind`** — A syscall that pins a memory region to a specific NUMA node, so the kernel won't place its physical pages elsewhere.
- **TLB pressure** — The CPU caches recent virtual-to-physical address translations in the TLB (translation lookaside buffer), which is small. More, smaller pages exhaust it faster than fewer, larger ones — that exhaustion is "TLB pressure."

**Diagram (excerpt from Phase 4), using Mermaid because the structure is a layered dependency chain:**

```mermaid
graph TD
    A[Public safe API] --> B[Allocator trait impl]
    B --> C[NUMA-aware region manager]
    C --> D["unsafe core: mmap"]
    C --> E["unsafe core: madvise(MADV_HUGEPAGE)"]
    C --> F["unsafe core: mbind"]
    D & E & F --> G[Linux kernel]
```

**One build-plan task (Phase 7), showing the right level of detail:**

> **Task 4 — Bind allocated regions to a NUMA node**
> **Goal:** Given a raw `mmap`'d region from Task 3, pin it to a caller-specified NUMA node so all its physical pages resolve to that node's local memory.
> **Why this task:** This is the core value proposition of the crate — without it, you just have a hugepage allocator, not a NUMA-aware one. You'll learn how Linux's memory policy syscalls interact with pages that are already mapped but not yet faulted in.
> **Research pointers:** the `mbind(2)` man page, in particular the `MPOL_BIND` mode and the difference between binding at allocation time vs. after pages are already resident; `numactl --hardware` for inspecting node topology on your dev machine; the `libc` crate's raw bindings for `mbind` if you're not writing the syscall wrapper by hand.
> **Definition of done:** Allocate a region, bind it to node 0, then use `move_pages` or `/proc/self/numa_maps` to confirm the resident pages are actually on node 0 rather than wherever the kernel happened to place them by default.

**What that same task would look like if it violated the no-hand-holding rule (don't do this):**

> ~~Call `libc::mbind(ptr, len, MPOL_BIND, &nodemask, maxnode, 0)`. First convert your node ID into a bitmask with `1 << node`, then pass a pointer to it as `nodemask`. Set `maxnode` to `nodemask_bits + 1`. Check the return value for `-1` and read `errno` if it fails.~~

The good version tells the user what to build and points them at where to learn how; the bad version writes the function call for them. That gap — outcome-and-pointer versus filled-in call — is what every task in the build plan should preserve.

## File naming and delivery

Derive a short slug from the project name (e.g. "numapool" for the NUMA allocator crate). Produce, over the course of the phases:

- `<slug>-design-draft.md`
- `<slug>-design-final.md`
- `<slug>-reference.md`
- `<slug>-build-plan.md`

Build longer documents (the reference doc and build plan are usually the longest) iteratively rather than in one giant pass — draft the structure, fill it in section by section, then review before finalizing. After creating or updating a file, present it to the user so it's actually visible and downloadable, and give a short chat summary of what's in it rather than repeating its full contents inline. The chat and the file should complement each other: the file is the artifact the user keeps and works from; the chat is where you walk them through it and hold the conversation about it.