# From accurate summaries to textbook passages

These are short excerpts from possible chapters about Parcel, a system for downloading files in pieces from peers or a central server. Each summary is plausible and incomplete. Read the expanded passages for the moves they make. Invent new situations and language for the project at hand.

## Domain knowledge and representation

**Too thin**

> Parcel uses a manifest to calculate each chunk's byte range. The last chunk can be shorter.

**Developed passage**

Imagine that we have agreed to send a ten-byte file in envelopes that hold four bytes apiece. We number envelopes from zero so that multiplying the envelope number by four gives the position of its first byte. How much room should we reserve for envelope 2?

~~~text
Byte offset     0 1 2 3   4 5 6 7   8 9
File            A B C D   E F G H   I J
Envelope        └──0──┘   └──1──┘   └2┘
~~~

*Figure 1. The last envelope starts at offset eight, leaving only two bytes to send.*

We know where to begin. We still need to know when to stop. If we always insist on four bytes, we'll turn down a perfectly good delivery of I and J. If we accept any short delivery, we'll happily take I alone. How could the recipient tell that J was missing?

The sender and recipient need a shared description of the file. Parcel calls that description a *manifest*. Among other things, it records the total length and the chunk size. Those two numbers let the recipient work out the expected length before seeing any data.

Open `src/content.rs` at `Manifest::chunk_range`. Parcel uses one mebibyte per chunk, or 1,048,576 bytes. Our tiny envelopes make the same arithmetic fit on the page.

~~~rust
let start = index as u64 * self.chunk_size as u64;
let len = (self.total_len - start).min(self.chunk_size as u64) as usize;
~~~

For envelope 2 we have ten minus eight bytes remaining. The smaller of two and four is two. Try envelope 0. Now there are ten bytes left, and the capacity of the envelope wins.

Look just above those lines. Why reject an index equal to the number of chunks? Our file needs three envelopes. Asking for number 3 would put the starting position at twelve. We'd already be beyond the end before attempting the subtraction. The check protects the arithmetic as well as the meaning of the request.

**What to notice.** The toy scale is explicit, the picture answers a question, and an ordinary bounds check becomes a consequence of the model.

## Algorithm and trade-off

**Too thin**

> The scheduler implements rarest-first scheduling and chooses peers with spare capacity.

**Developed passage**

Ada has chunks 3 and 8. Ben has only 3. Each can handle one more request. For the moment, the central server is unavailable. If we ask Ada for chunk 3, what can Ben do while we wait?

Absolutely nothing. The only piece left is the one he doesn't have.

Let's spend Ada's slot on 8 instead. Now Ben can send 3. We haven't made either machine faster, yet both can start immediately. We made a better decision by counting how many choices we'd have for each piece.

| Chunk | Advertised by | Choices | Who gets the request? |
|---|---|---:|---|
| 8 | Ada | 1 | Ada |
| 3 | Ada and Ben | 2 | Ben |

*Table 1. Giving the scarcer chunk first choice keeps both peers busy in this example.*

This is the intuition behind *rarest first*. It's a rule of thumb. We counted sources, and we know nothing yet about how quickly either peer can deliver a byte.

Now imagine Ada's slot is occupied by an earlier transfer. Does 8 have one supplier or zero?

In `src/scheduler.rs`, find `SchedulerPolicy::tick`. Compare the filter inside `missing.sort_by_key` with the one just before `min_by_key`. In the first, Ada still counts if she passes the usability check and advertises 8. In the second, Parcel also asks whether she has a free slot. Both answers to our question were useful. One peer has the piece. Zero can send it right now.

The scheduler considers 8 first, finds no free peer and, assuming the origin deadline hasn't arrived, moves on to 3. Ben can start. Giving 8 priority never required holding Ben idle until Ada finished.

**What to notice.** A second example exposes a distinction the algorithm's name hides. The prose describes the actual filters without claiming the heuristic always minimizes completion time.

## Libraries, concurrency and architecture

**Too thin**

> Parcel uses a Tokio semaphore and `spawn_blocking` for backpressure.

**Developed passage**

A peer has asked us for a chunk. While we read it from disk, another peer sends the answer to a question we asked earlier. Why should that answer have to wait for our disk?

Parcel has one task driving its network event loop. Until that task returns to the loop, it cannot process the incoming answer. Tokio's `spawn_blocking` gives the potentially blocking work a separate place to run. The loop can return to handling events.

That solves one problem and leaves us with a new one. Suppose requests arrive faster than the disk can serve them. Where will the unfinished work accumulate?

### Eight tickets

Picture eight tickets in a bowl. Take one before handing off a job. Return it when the job finishes. If the bowl is empty, you have a choice. You can stand there waiting, or you can tell the customer you're busy. Remember who would be standing there in our program. It's the same task that needs to handle everyone else's replies.

In `src/net.rs`, the bowl is a semaphore created in `swarm_loop`. Its initial supply comes from `MAX_UPLOADS`. Follow an incoming request into `handle_swarm_event` and look for `try_acquire_owned`. The word *try* matters. With all eight permits held, Parcel attempts to send `Response::Busy` and returns control to the loop.

What keeps a ticket out of the bowl after the event handler returns? Find these lines in the same branch.

~~~rust
tokio::task::spawn_blocking(move || {
    let _permit = permit;
~~~

*Excerpt from the start of the worker closure.* The `move` carries the permit into the job. The local binding keeps it alive until the closure exits. Dropping the permit gives the semaphore its capacity back. Releasing it as soon as the handler returned would count the time it took to submit work and miss almost all the time spent doing it.

Here's a subtle limit to the ticket analogy. Follow the worker to `tx.try_send`, then find `send_response` in `swarm_loop`. The worker tries to pass a prepared response back to the loop. It can finish before the loop has sent a byte of that response. The eight tickets bound work holding permits. They give us no guarantee that at most eight replies are traveling over the network.

A queue could absorb a short burst and spare the ninth caller a retry. It would also need a capacity limit and a policy for requests that grow stale. Parcel chooses an immediate busy response at this boundary. To see the cost of that choice from the other end, look for `Response::Busy` in `validate_response`. The caller receives a protocol error. If it still wants the chunk, it must arrange another attempt.

**What to notice.** The detour into permits answers a specific question about ownership. Following the result back to its consumer establishes the exact limit of the guarantee.
