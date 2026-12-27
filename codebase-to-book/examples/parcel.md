# Who gets the next reply?

Parcel downloads a file in pieces called *chunks*. Asking for several at once lets a fast transfer finish while another one stalls. That small convenience changes what the network code has to remember.

Imagine two tasks sharing Parcel's network connection. We'll call them Ada and Ben. By following their requests through `src/net.rs`, we'll see how each task gets its own result even if the replies arrive in reverse order, and why a timeout has to do some of the same work as a successful reply.

Ada asks for chunk 3. A moment later Ben asks for chunk 8. Both requests go to the same machine. A reply comes back from that machine carrying a perfectly good chunk.

Whose desk should we put it on?

With one request in flight we had a wonderfully cheap way of remembering the answer. There was only one person waiting. We could even have thrown away their name as soon as we handed them the reply.

Let's keep the names in a queue. Ada arrived first, so she gets the first reply. Ben gets the second. That works beautifully until the other machine happens to have chunk 8 ready while it's still looking for chunk 3. Now both deliveries are wrong. We've managed to introduce a bug without losing a single byte.

We could make Ben wait until Ada's request finishes. In fact that's a good way to simplify a client that rarely has two things to do. But we started sending several requests precisely so that one slow read wouldn't hold up the rest.

## Two receipts for the same purchase

Perhaps we can write the chunk number beside each name. Before we commit to that, let Ben change his mind. He wants chunk 3 too. Ada's request times out. Ben's succeeds. Which of the two entries marked “3” should the timeout erase?

We need a name for the act of asking. Even when the questions are identical, we asked twice.

Give Ada's request the number 41 and Ben's the number 42. These are local labels for our experiment. When we hear about a completion, we'll get the corresponding label back. Cover the last column of Table 1 and fill it in as you go.

**Table 1. Each completion crosses out one outstanding request.**

| Event | Still waiting | Recipient |
|---|---|---|
| Ask 41 | 41 → Ada | — |
| Ask 42 | 41 → Ada, 42 → Ben | — |
| Reply 42 | 41 → Ada | Ben |
| Timeout 41 | empty | Ada |
| Another completion for 41 | empty | — |

That last row is a test we invented. It lets us ask a question about our own bookkeeping without making any claim about which events the network library will produce.

## Who writes the number on the receipt?

Open `src/net.rs` at `handle_command`. Find `Request::Chunk { id: id.0, index }` and follow the next few lines. Look for two different meanings of “ID”. Which one becomes the key in the map?

The `id` inside the message identifies the artifact. Ada and Ben may be reading the same artifact, even the same chunk. The value returned by `send_request`, called `req_id`, identifies this particular attempt. That's what Parcel passes to `pending.insert`.

Here's where the division of labor matters. Parcel uses libp2p for the conversation with the other machine. In the locked [request-response library, version 0.30.0](https://docs.rs/libp2p-request-response/0.30.0/libp2p_request_response/struct.Behaviour.html#method.send_request), sending a request gives the local program an `OutboundRequestId`. The response or outbound failure event carries that identifier. The library can tell us “this is the answer to 42”. It has no idea who Ben is.

How does Parcel keep track of Ben? Look back at `NetHandle::call` in the same file and find `oneshot::channel()`. Tokio gives the caller two ends of a channel for a single result. Ben's task keeps the receiving end, `rx`, and waits on it. The sending end, `tx`, travels with the command. By the time we reach `pending.insert`, that sender is wrapped inside `RrReply::Chunk`. The “name” in our table is really a way to wake up the right waiting task.

## Why a lookup isn't enough

In `src/net.rs`, find the `Message::Response` arm of `handle_swarm_event`. Before looking at the next four lines, decide which operation on a Rust map would both retrieve Ben's sender and cross his entry off our list.

~~~rust
if let Some(PendingRequest::Rr { reply, expect }) = pending.remove(&request_id)
{
    reply.finish(validate_response(expect, response));
}
~~~

Follow 42 again. Rust's `HashMap::remove` takes the entry out of the map and returns its value inside `Some`. A second attempt to remove the same key finds `None`. A lookup with `get` would leave the entry in place and give us only a borrowed reference. That's important here because `RrReply::finish(self, ...)` takes ownership of the reply.

Where we stored “Ben”, Parcel kept two things together. The first, `reply`, knows how to reach Ben's waiting task. The second, `expect`, describes what sort of answer we owe him. The pattern opens that pair only when the lookup yields a pending request of this kind. An absent entry skips the body entirely.

Now suppose the reply has the right number but the wrong kind of message. We know exactly who deserves an explanation. Removing the entry gives us the route back to Ben even if validation produces an error.

Try one more source visit. In `validate_response`, find the arm for `ExpectedResponse::Chunk`. Would passing this check establish that the bytes belong to chunk 3?

That arm calls `chunk_size_ok()`. Rejecting an oversized message still leaves room for a perfectly sized chunk full of the wrong bytes. Matching an answer to a caller, checking the message shape and establishing content integrity are three different jobs.

Now find the other `pending.remove` in `handle_swarm_event`. The outbound failure handler needs that route too. When 41 times out it removes Ada's entry and sends her the error. No successful response is needed to clear her place.

We can now say precisely what crossing out the entry buys us. Between insertion and any reuse of that number, at most one completion can take the route back to the caller. Can we also promise that every caller hears back?

<details>
<summary>What the empty map can't tell us</summary>

Imagine we take Ada's entry and then stop before sending her result. The map is empty and we've delivered nothing to her. Even a successful lookup says nothing about whether the receiver is still there. To reason about progress we have to follow the task that takes events from the network and the task waiting at the other end.

</details>


We bought the freedom to finish out of order by keeping one entry for each unanswered request. If a thousand requests stall, a thousand routes back to waiting tasks stay in memory until something settles them. That gives us a reason to look upstream. Who decides how many requests Parcel may start in the first place?
