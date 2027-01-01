# Document templates

Scale depth to the project. A small CLI may need a page per file; a distributed system needs much more. Keep every section that applies, and leave out those that do not.

## README.md
- One line on the project and a link to the source idea.
- Table: document and what it covers.
- Reading order, saying when to keep each file open.
- Shared conventions: the terms and units all files rely on.

## 01-overview.md
1. **Glossary**: every term a generalist programmer may not know, one or two sentences each, saying how the project uses it.
2. **Project overview**: the conventional approach and its limits; what this project changes; the end-to-end flow from user input to result; numbered responsibility areas; constraints, boundaries, non-goals; what success looks like.
3. **Architecture diagram** (Mermaid), plus a sequence diagram for the most important multi-party or recovery flow.
4. **Architecture explanation**: paragraphs headed "Why X instead of Y?" for each significant choice, including what it costs.
5. **Component breakdown**: one subsection per module, with the same names as the code layout: responsibility, neighbours, what it does not do.

## 02-code-design.md
1. **Layout**: file tree, including test files, one comment per file.
2. **Dependencies**, with the features needed.
3. **Per module**: public types and signatures in code blocks, without bodies; then the invariants and the reason for any surprising field.
4. **Core algorithms**: numbered steps or checks in order, stating what each failure returns. Use a table for any rule with several variants.
5. **Concurrency model**: tasks, who owns which state, channels, what happens when a channel is full, shutdown.
6. **Config schema**: fields, types, defaults, validation rules.
7. **User interface**: commands or API, their messages and output format.
8. **Error model**: error types per module, and which failures are logged, returned or fatal.
9. **Test strategy**: table of test file and named cases, and how to make timing and network tests deterministic.

## 03-protocol-reference.md
1. **Constants**: table of name, value, meaning. This is the only place values are defined.
2. **Encodings**: field by field (order, type, notes), framing diagram, and why determinism matters where data is signed or stored.
3. **Messages**: for each, the trigger, contents, limits, reply and refusal. Argue why the exchange converges or terminates.
4. **Trust model**: table of surface and gate, then the reason for each gate and what it does not protect against.
5. **Example config**, complete and valid against the schema.
6. **Interface reference**: table of command, request, response stream; example output.
7. **Deep-dive notes per module**: APIs, man pages, RFCs and papers to read, with what to look for in each.

## 04-build-plan.md
- A short working-style note: tests go with each task, and the build stays green.
- Tasks numbered across the project and grouped under the input's milestones (or your own). Each has:
  - **Design**: the sections of `02` and `03` it implements
  - **Goal**: the outcome
  - **Why / what it teaches**
  - **Research pointers**: exact names
  - **Definition of done**: named tests and cases, or observable behaviour
- A final verification task covering every done criterion on the real target.
- **Traceability table**: done criterion to task numbers.
- **Milestone checkpoints**: one line each on what can be demonstrated.
