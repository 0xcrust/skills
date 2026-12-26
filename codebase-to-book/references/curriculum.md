# Plan for independence

Use this when outlining a book, resuming after a gap or untangling an overloaded chapter. Keep planning notes separate from reader-facing prose. Choose a small number of high-value decisions to explore in depth.

## Start with the experience

Write down the shortest observable task that would make a reader recognise the product. For a file distributor this might be getting a named file from one local process to another and checking the bytes. A test that a module loads won't show them why they came.

Choose an early runnable miniature. Use real project code when that makes the idea easier to see. If the authentic path requires five chapters of machinery, demonstrate the behaviour with a tiny local substitute or a verified run of the target. Label which parts are borrowed, simulated or omitted. Never imply a substitute implements the eventual guarantees. Use the same input again when the real path takes over. If even a demonstration needs unavailable equipment, trace the task on paper and name the first checkpoint readers can actually run.

Sketch the route from input to result. At major changes revisit the same diagram, marking which pieces the reader owns, the part being added and the part still standing in. Keep only arrows justified by a data flow or call. At the end remove every temporary part from the project. A scratch experiment never enters it.

## Work backwards from the next decision

Build a small prerequisite graph in `notes/map.md`. Each arrow means “a reader needs the left idea to understand the right one”. Use a short list of edges or a table. Track unfamiliar terms, operations and tool knowledge that decisions rely on. Avoid cataloguing every identifier.

Example for an instrument that transmits decimal temperatures in pieces:

| Idea | Needs | First encounter | Next evidence |
|---|---|---|---|
| A delivery can end inside a number | Reading a string | 1.1, move the cut | Predict a bad reading |
| Split with a trailing separator | Strings and lists | 1.1, compare two cuts | Explain the empty final piece |
| Preserve an unfinished field | Both discoveries above and slicing | 1.2, paper trace | Complete the next row unaided |
| Validate a completed reading | Previous rule and integer conversion | 1.3, split a negative value | Diagnose a missing sign |
| Work with two devices | Ownership of unfinished text | Integration exercise | Separate interleaved readings |

Walk each row from the reader's assumed knowledge. A prerequisite must be assumed explicitly or demonstrated earlier, including earlier in the same chapter. A passing mention counts only as a preview. If two topics appear to need one another, introduce a concrete instance of one first. For instance, deliver two fixed strings by hand before discussing why a network might divide them. Revisit the deeper explanation once the reader has observed the effect.

Keep file dependencies separate. A compiler may need a declaration long before readers need to understand every use of it. Explain the declaration's immediate job and point to the section where its behaviour becomes observable.

## Give a chapter one question that matters

Record the symptom, a plausible prediction, the smallest input that decides between explanations, the new capability, and the evidence that closes the question. For example, “Can a single comma finish a number?” forces us to distinguish completed fields from characters in a delivery. Specify the separator and pending state before asking. Revisit the opening case in the real program. If a section answers an unrelated question, move it to its own milestone or an optional design note.

## Withdraw help one decision at a time

Record what the reader has actually done with each important idea. Adjust assistance by familiarity, even within a single listing.

| Prior opportunity | Next task | Help to provide |
|---|---|---|
| None | Follow a worked example | Explain every unfamiliar move |
| Watched a demonstration | Complete a missing step | Give the signature and trace the first case |
| Practised with guidance | Implement a variation | Give the constraints, check and optional hint |
| Succeeded on related tasks | Choose a design | Specify observable outcomes and trade-offs |

A static manuscript cannot know which readers succeeded. Offer a route back to the worked example. Restore guidance for a new API, unfamiliar language feature or changed assumption. Always supply a full solution after the attempt. A reader following just the main path must still reconstruct the exact project.

## Bring the pieces together

At an integration boundary, ask for a task that uses two or more earlier lessons in a new combination. Give the starting state, permitted tools, success case, awkward case and a way to check independently. Separate the prompt, optional hint and verified solution so readers can stop scrolling. State what a different valid solution must preserve.

For a content store, try importing a small file, reopening the store in a new process and verifying the final partial chunk. A check against data still in memory misses the point. A useful extension changes one assumption, such as the available space. Give a reasoned answer and acceptance criteria for open design questions. Put optional implementations in scratch space and return to the unchanged chapter checkpoint.

At the end ask readers to design or diagnose an unfamiliar variant before showing the answer. Update the concept record with any skill the book expected but never let the reader practise.
