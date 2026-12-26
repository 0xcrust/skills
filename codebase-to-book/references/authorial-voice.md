# Writing a technical textbook

Write as a programmer investigating a question alongside a curious colleague. Use an original voice. Treat other books as examples of teaching technique. Use the project's own problems, illustrations, sentences and section titles.

## Let the reader discover something

Open at the interesting moment. What looked reasonable until we tried it? A question earns its place when the reader has enough information to guess, and the next few paragraphs reward the guess.

Compare “This chapter implements a buffered parser” with this opening:

> The weather station sent us three temperatures. Our program received them in two reads. Where did the third reading go?
>
> Take a pencil and put a vertical line anywhere in the string `21,19,24,`. You’ve just done something the operating system is free to do. It can hand us the bytes to the left of your line now and the rest a little later. Put the line between the 1 and the 9 and we have an interesting problem.

Now try the awkward cut. Let a value, an error or a diagram answer the question. Introduce the technical name once readers have something to attach it to. Follow an analogy back to real operations and explain where it breaks down.

## Sound like a person who has tried this

- Use “you” for things readers can try and “we” for a shared line of reasoning. Prefer a precise verb to an adjective about how interesting something is. Admit a subtlety before asking readers to rely on it.
- Vary pace. Give a surprising result a short sentence. Spend a paragraph following the consequence. Use lists for genuine choices or procedures. Let consecutive paragraphs carry an argument without a new heading at every turn.
- Predict the reader's objection. If a cheaper design works on the happy path, acknowledge that and find the smallest input on which it stops working. Give the design credit for what it still does well.
- Keep the narrative moving. Cut repeated roadmaps, promises to explain, identical opening formulas and line-by-line translations. A subsection title such as “Who owns the unfinished reading?” tells the reader more than “Step 3”.
- End on an earned insight. Name a second domain where the same rule applies, and ask which assumption changes. Carry one unresolved consequence into the next section.

## Give readers landmarks

Number consequential listings, figures and tables within the chapter. Give each a caption that makes a specific claim. Refer to it when interpreting the result and link back when it matters later. Keep the path and operation visible beside every replay marker. Omit numbering for routine commands.

Draw when the layout, order or lifetime is hard to hold in memory. Use a byte diagram for encoding, a timeline for concurrency, a sequence diagram for a conversation or a state table for a loop. Introduce the question before the figure. Explain how to read one row or arrow and what follows from it. Verify labels and units against the running example. Provide a text explanation even when the renderer supports graphics.

Use a short **Under the hood** aside for optional depth or a **Warning** for a consequential pitfall. Keep essential reasoning in the main text. A page of callouts usually means the argument needs reorganising.
