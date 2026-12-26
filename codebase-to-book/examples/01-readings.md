# 1. Where did the third temperature go?

At nine in the morning the temperature on the roof of our building went from 21 degrees to 1 degree and back up to 9 degrees in less than a second. Nobody downstairs noticed.

We have two promising lines of enquiry. Perhaps we should send somebody up to look at the thermometer. Or we could take a look at the few lines of Python we wrote yesterday.

Let's start somewhere cheaper still. What did the thermometer actually send?

~~~text
21,19,24,
~~~

That's a perfectly respectable set of readings. The little computer on the roof sends the temperature in whole degrees, followed by a comma. The comma is part of the arrangement we made with the person who programmed the device. A comma after the last reading might look a little fussy. By the end of this chapter I think you'll be rather fond of it.

Our job is to turn the incoming characters into a sequence of numbers. We'll build a small Python module that can do this even when the readings arrive a few characters at a time. You'll need Python 3.9 or later, a text editor and an empty project directory. The examples use a Unix shell. Run the project commands from that directory.

When you see **create**, start a new file. **Append** adds to the end of an existing file. **Replace** swaps the first block for the second. Copy blank lines inside the listings too, including any above the first line of code, and end each file with a newline.

You can leave the thermometer where it is. We'll reproduce the problem on the desk.

### The whole job in six lines

Let's see the instrument working under ideal conditions. In an empty scratch directory outside your project, create `desk.py`. Our simulated thermometer delivers the entire message at once. The `split` method cuts the message at every comma. The loop visits each resulting piece of text, which we'll call a field. For now we'll ignore empty fields and ask `int` to convert the others to numbers.

<!-- experiment: desk.py -->

~~~python
message = "21,19,24,"
values = []
for field in message.split(","):
    if field:
        values.append(int(field))
print(values)
~~~

Run the miniature reader in that scratch directory.

<!-- run -->

~~~sh
python3 desk.py
~~~

<!-- stdout -->

~~~text
[21, 19, 24]
~~~

The empty square brackets gave us a list with no readings. Each call to `append` added a number to its end. You might wonder about the condition `if field`. Python treats an empty string as false. With a comma at the end of the message, there's an empty field after the last separator. We'll soon find out why ignoring every empty field is risky.

We've just dealt with a whole morning's worth of data in one go. The computer on the roof has no idea when our morning ends. It keeps sending temperatures. What if we run the same little loop on each delivery as it arrives?

## 1.1 What did the program see?

Take a pencil and draw a line anywhere through that row of readings. The part on the left is what our program received the first time it asked for data. The part on the right arrived a little later.

Where would you put the line to get a temperature of 1 degree?

**Figure 1.1. Two deliveries of the same nine characters**

~~~text
character position    0  1  2  3    4  5  6  7  8
                      2  1  ,  1  | 9  ,  2  4  ,
                      ----------    -------------
                       first read    second read
~~~

Look at position 3. The digit there belongs to the number 19. If you cover up the right side of the figure, what evidence do you have that another digit is coming?

None. So far, a reading of 1 degree is entirely plausible. A reading of 10 degrees would be consistent with the evidence too. We could sit here for quite a while guessing what the weather is doing. The useful observation is that we need another character.

A program can ask an operating system for some data and receive less than it asked for. Perhaps that's all that's available right now. Perhaps we deliberately chose a small amount of space to receive it. Either way, the program that chose the size of the delivery and the person who decided where a temperature ends have made two independent decisions.

It helps to have a name for each unit. We'll call whatever arrives in a single delivery a *chunk*. One complete reading, including its comma, is a *record*. Finding the boundaries of records in a stream of data is called *framing*.

For the rest of the chapter we'll work with text that has already been decoded into Python strings. This lets us move the boundary in figure 1.1 wherever we please. A real connection supplies bytes. If you've ever seen an accented letter take up more than one byte, you might already see another place where an unfortunate cut could land.

### A small experiment with scissors

Try the following in a separate empty scratch directory. Leave the project directory alone for a moment. The experiment will deliberately make the mistake that gave us our rather dramatic weather report.

This time we'll inspect the pieces from `split` before throwing anything away. What happens when the comma falls just outside a delivery?

**Listing 1.1. Asking each delivery for its temperatures independently**

Save this scratch program as `cut.py`.

<!-- experiment: cut.py -->

~~~python
message = "21,19,24,"
for cut in (3, 4, 5):
    left = message[:cut]
    right = message[cut:]
    print(cut, left.split(","), right.split(","))
~~~

The two expressions in square brackets are *slices*. The first takes everything up to, but excluding, position `cut`. The second starts at that very position. Put the two strings back together and you'll always recover the original message. At position 4 the left string contains four characters, even though its last character occupies position 3. We started counting at zero.

Run the experiment in the scratch directory.

<!-- run -->

~~~sh
python3 cut.py
~~~

<!-- stdout -->

~~~text
3 ['21', ''] ['19', '24', '']
4 ['21', '1'] ['9', '24', '']
5 ['21', '19'] ['', '24', '']
~~~

There are our two improbable temperatures, sitting either side of the gap in the middle row. Notice that Python has done exactly what we asked. There's no reason for the string on the left to know about the string on the right.

The bottom row is more treacherous. If we throw away all the empty strings and convert the rest to integers, we'll get exactly the answer we wanted. We could ship that version of the program and watch it work for weeks if the readings happened to arrive in convenient batches.

Now look at the first row. The empty string after `'21'` is telling us something useful. We saw a comma and have accumulated zero characters towards the next reading. In the second row we've accumulated one character. In both cases, the last piece of the left list tells us how much unfinished work we have.

That suggests an inexpensive repair. We'll keep the last piece.

## 1.2 A reader with a very short memory

Return to the empty project directory. We're going to keep two things separate. One part of the program will figure out where a number ends. Another will decide what the characters inside that number mean. You can find the end of a word in a language you don't speak, provided somebody has told you how the words are separated.

Let's do the first job by hand. Start with an empty scrap of paper. Each time a chunk arrives, put the characters on the paper in front of the chunk, then split the combined string at commas. Hand over all the pieces except the last. Erase the paper and write that last piece on it.

**Table 1.1. The scrap of paper between calls**

| Paper before | Delivery | Combined text | Hand over | Paper after |
|---|---|---|---|---|
| Empty | `21,1` | `21,1` | `21` | `1` |
| `1` | `9,24` | `19,24` | `19` | `24` |
| `24` | `,` | `24,` | `24` | Empty |

The third delivery is my favourite. It contains no digits at all, yet it gives us a whole temperature. It supplies the one piece of information we were missing about 24. The number is finished.

We could keep the scrap of paper in a variable that every part of the program can see. That would be awkward the day we fitted a second thermometer. Imagine completing a number that began on the roof with a digit from the basement.

Instead we'll give the job to a function. We'll hand it the unfinished text explicitly and ask for the next scrap of paper back. This makes the entire history that matters visible at the point where we call the function.

**Listing 1.2. Separate complete fields from the unfinished tail**

Create `readings.py` with this function.

<!-- file: readings.py -->

~~~python
def separate(pending, chunk):
    pieces = (pending + chunk).split(",")
    return pieces[:-1], pieces[-1]
~~~

We have two different uses of the minus sign here, both worth a moment. In Python an index of `-1` counts one place back from the end of a sequence. The expression `pieces[-1]` asks for that last item. Put a colon in front of the index and you get a slice again. The stopping point is excluded, so `pieces[:-1]` gives us a list containing everything except the last item.

Imagine pausing the function on the second row of table 1.1. The name `pending` refers to the string `"1"`. The name `chunk` refers to `"9,24"`. Addition joins those two strings before we do the split. When we reach the return statement, the list has two elements, `"19"` and `"24"`. The function returns a pair consisting of a one-element list and a string.

Why go to the trouble of returning a list when there's only one finished number? Slide the pencil line to the right. A single call might finish a hundred numbers. It might also finish none.

Try the case where the first two deliveries are just `"2"` and `"1"`. There isn't a comma in either string. Splitting a string that contains no separator produces a list containing the entire string. That gives us a pleasantly uneventful way of handling the case where we haven't finished anything yet. The last item holds everything and the slice before it is empty.

### What survives a delivery?

The advantage of a small function like this one is that we can ask it a question without running the rest of the program. Let's pin down the most important promise it makes.

After each call, every character since the most recent comma must be in `pending`, in the order it arrived. If we haven't seen a comma yet, that means every character since the beginning. Computer scientists call a statement that remains true at a particular point throughout a computation an *invariant*. A good one tells you where to look when things go wrong.

**Listing 1.3. Stop the program at the first lost digit**

Create `test_readings.py` beside `readings.py`.

<!-- file: test_readings.py -->

~~~python
from readings import separate

fields, pending = separate("", "21,1")
assert fields == ["21"]
assert pending == "1"

fields, pending = separate(pending, "9,24")
assert fields == ["19"]
assert pending == "24"
~~~

The first line makes the function from our other file available here. Python looks for the module by its name, so we leave off the `.py` ending. On the line below it, two names on the left of the equals sign receive the two parts of the returned pair in order. This is called *unpacking*.

Each assertion is a claim that Python can check. A false claim stops this ordinary, unoptimised run at the offending line. Keeping the two claims separate gives us a little diagnostic help. If we get the right list of fields and the wrong tail, the customer may receive a correct temperature now and an incorrect one later.

Run the file from the directory containing both files.

~~~sh
python3 test_readings.py
~~~

A successful run returns you to the prompt without printing anything. If Python says it can't import `separate`, check the filename and whether the definition was saved. If the second pair of assertions fails, look at the first argument to the second call. It's remarkably easy to start with a fresh piece of paper every time.

**Your turn.** Add the third row of table 1.1 to the end of the test. Pass the previous tail and a single comma to `separate`. Check both halves of its result. What type should the item in the list have?

Compare your answer with listing 1.4. If you wrote a different version, replace your attempt with the printed one. Otherwise keep your matching copy. If you haven't written it yet, append these lines to `test_readings.py`.

<!-- append: test_readings.py -->

~~~python

fields, pending = separate(pending, ",")
assert fields == ["24"]
assert pending == ""
~~~

Those quotation marks around 24 matter. We're still dealing in text. So far the same function could separate the names of railway stations, provided nobody put a comma in a name.

## 1.3 When does a string become a temperature?

Our colleague on the roof has one more request. The next device is going outside in winter and we'd better be able to cope with negative numbers. Do we need to change the way we handle a delivery?

Try drawing the line immediately after the minus sign in `-7,`. The first call to `separate` keeps the sign. The next call puts it back in front of the digit. By the time anyone has to decide whether the sign is legal, the entire field is available.

This is a useful place to draw a boundary in our own program. We'll use Python's `int` function to turn a complete field into an integer. For this version of the device we'll accept the forms of decimal text that Python accepts, including whitespace around a number. A stricter device specification would need a separate check.

There's a decision we can't pass on to `int`. What should we do if the connection ends while the paper still has something on it?

Suppose the last characters we received were `21,1`. We could be looking at the start of 19. Reporting 1 would turn a broken connection into a plausible measurement. Silently discarding the digit would hide the broken connection. We'll make the caller choose what to do about a failed batch by reporting an error.

**Listing 1.5. Convert only complete readings and check the tail when input ends**

Append this second function to `readings.py`, below `separate`.

<!-- append: readings.py -->

~~~python


def temperatures(chunks):
    pending = ""
    values = []
    for chunk in chunks:
        fields, pending = separate(pending, chunk)
        for field in fields:
            values.append(int(field))
    if pending:
        raise ValueError("unfinished reading")
    return values
~~~

Read the indentation like a timetable. The assignment to `pending` at the top happens once per batch. The call to `separate` happens once per delivery. The call to `int` happens once per complete field. These are three different clocks. Our original attempt went wrong because it assumed the last two clocks ticked together.

The method `append` adds one item to the end of a list. With the deliveries from table 1.1, the list grows first to `[21]`, then to `[21, 19]`, and finally to `[21, 19, 24]`. Those are numbers now. We could add them up or compare them with a warning threshold.

The line beginning with `if` is back at the indentation of the outer loop. It runs once we've exhausted the supply of chunks. An empty string counts as false here. Any remaining character, even a single zero, takes us into the error branch. Raising an exception interrupts the normal return from the function. A caller can handle that exception, but it won't accidentally receive a perfectly ordinary list of temperatures.

Think about what would happen if we moved those two lines one indentation level to the right. The very first row of table 1.1 would raise an error. We'd be declaring the transmission over at the end of every delivery. We've met that mistake before, wearing slightly different clothes.

### Is an empty delivery the end?

Some interfaces use a read of zero bytes to signal that a connection has closed. Our function accepts a collection of strings. It has a separate signal for the end of the collection, namely the moment the loop runs out of items. An empty string inside the collection is harmless. The code that eventually adapts a particular device to this interface will have to honour the device's rules.

You can use the distinction to set a rather good trap for our function. Deliver the minus sign, then an empty string, then the rest of the number. The sign should survive two trips around the loop.

**Listing 1.6. A sign can arrive before its digit**

At the top of `test_readings.py`, replace the first block with the second so we can call the new function.

<!-- edit: test_readings.py -->

~~~python
from readings import separate
~~~

~~~python
from readings import separate, temperatures
~~~

The import now exposes both levels of our program. We can ask a narrow question about what stayed on the paper, or a broader question about what a weather application would actually receive.

Append the following check to `test_readings.py`.

<!-- append: test_readings.py -->

~~~python

assert temperatures(["-", "", "7,"]) == [-7]
~~~

There's an advantage to choosing a minus sign for this test. Converting the sign to an integer on its own would fail. If you accidentally move the conversion ahead of the framing step, this small example is likely to tell you exactly where you did it.

## 1.4 How many cuts should we try?

We've chosen the examples so far to illustrate particular ideas. You might reasonably be suspicious of a test suite written by the person who chose all the examples. What if there's a cut I haven't thought of?

Our original message contains nine characters. Before the first character, after the last one, and between every adjacent pair, there are ten places to draw a single line. Trying them all is easier than arguing about which ones are interesting.

**Listing 1.7. The readings must agree at every possible single cut**

Append this loop to `test_readings.py`.

<!-- append: test_readings.py -->

~~~python

message = "21,19,24,"
for cut in range(len(message) + 1):
    chunks = [message[:cut], message[cut:]]
    assert temperatures(chunks) == [21, 19, 24], cut
~~~

The function `len` counts characters here. Python's `range` stops just before its argument, which explains the extra one. The last iteration puts the complete message in the first delivery and an empty string in the second. If an assertion fails, the expression after the comma supplies a message. In our case Python will print the cut position that exposed the bug.

The right side of the comparison is deliberately boring. We know the answer because we can read the message. If we'd computed the answer with a second call to `temperatures`, a function that always returned an empty list could have passed every comparison.

We've covered every single cut of this particular message. Two cuts would let us isolate a digit in the middle of a number. Three would give us more arrangements still. The number of tests can grow much faster than the length of the message.

There's a useful way to think about why the code should keep working. At the beginning the paper is empty and we haven't seen any characters. Suppose the paper is correct just before a delivery. Any new field must either begin with what's on that paper or start after a comma in the new delivery. Joining the paper to the delivery puts both kinds of field in front of `split`. Keeping the last piece restores exactly the condition we started with. We can use the same argument after the next delivery, however many there are.

That's a small example of reasoning by induction. The tests give us concrete opportunities to find mistakes in the implementation. The argument explains why the number of deliveries shouldn't matter.

### A test that expects trouble

We still owe the person who runs the weather station a demonstration that a cut cable won't give them a misleading last reading.

**Your turn.** In `test_readings.py`, think of the shortest nonempty input that should raise `ValueError` when the batch ends. Choose one that Python could convert to an integer if we let it. How would you distinguish an unfinished field from a field containing an invalid number?

We can use a `try` block to run the operation and an `except` block to inspect a particular kind of failure. Python also lets us attach an `else` to the whole arrangement. It runs if the operation finishes normally. This time that would be the surprising outcome.

**Listing 1.8. A plausible last digit must still be rejected**

If you tried the exercise in the file, replace your attempt with this code. Otherwise append the answer to `test_readings.py`.

<!-- append: test_readings.py -->

~~~python

try:
    temperatures(["1"])
except ValueError as error:
    assert str(error) == "unfinished reading"
else:
    raise AssertionError("accepted an unfinished reading")
~~~

The digit 1 is a perfectly good integer. Here it's the missing comma that matters. Checking the message makes the test sensitive to the reason for the error. This also ties the test to our wording. A library with several callers that needed to distinguish errors might give this case its own exception type.

Run all the checks again.

<!-- check: python3 test_readings.py -->

~~~sh
python3 test_readings.py
~~~

The command completes silently. To see the result that started our investigation, ask Python to call the function directly. The `-c` option runs the short program inside the shell quotes.

~~~sh
python3 -c 'from readings import temperatures; print(temperatures(["21,1", "9,24", ","]))'
~~~

~~~text
[21, 19, 24]
~~~

The roof can wait.

### A comma too many

Before leaving the desk, try one more message on paper. A station sends `21,,24,`. The operator tells you the middle measurement went missing because a battery was being changed. Should we skip the empty piece?

Look at the list that `split` produces.

**Table 1.2. Two empty strings with different jobs**

| Piece | Position | What follows it? |
|---|---|---|
| `"21"` | 0 | A comma |
| `""` | 1 | A comma |
| `"24"` | 2 | A comma |
| `""` | 3 | The end of our delivery |

The empty piece at position 3 is our familiar scrap of paper. The empty piece at position 1 has a comma of its own. That makes it a complete field. An empty string has no integer value, so the conversion raises an exception.

Wouldn't it be kinder to skip that field? Suppose the station takes a measurement every minute beginning at noon. If we discard the empty field and pass on two readings, a caller that calculates the time from the position in the list will put 24 degrees at 12:01. The measurement was taken at 12:02. In a single afternoon, a few battery problems could move the hottest part of the day appreciably closer to breakfast.

We could agree on a special value that means “measurement missing” and preserve the position in the list. The caller would then need to know how to handle that value when computing an average. That's a change to the agreement between the device and its users. For now the reader rejects the batch and leaves that decision to the caller.

It's worth tracing the exception back to the function that raised it. The framing function found three complete fields, exactly as requested. The conversion failed because one of those fields didn't contain a number. Knowing which question each function answers narrows the search for a fault.

## 1.5 The price of keeping a scrap of paper

How large can that piece of paper get?

For a well-behaved thermometer, a handful of characters ought to do. Now imagine a loose connection that produces digits indefinitely and never produces a comma. Every trip around the loop leaves us with a longer string. We're also repeatedly asking Python to join and search that growing string. A perfectly reasonable solution for a short classroom experiment can become an expensive way to listen to a faulty device.

A limit on the size of each delivery alone won't save us. One character at a time is quite enough to cause the problem. We'd have to limit the length of an unfinished field across deliveries, and also check completed fields that arrived all at once. A separate issue is the list of finished temperatures. We keep every one of them until the batch ends. A station meant to run for a year should probably hand each reading to its consumer as soon as it's ready.

Those are two different memory budgets. One concerns the largest thing we haven't finished reading. The other concerns how many finished things the caller wants to keep.

### Take the idea somewhere else

**A log file arrives in blocks of 4,096 bytes. Can the last line of a block be printed immediately?**

<details>
<summary>Follow the last character</summary>

If a newline ends the line, you have evidence that the record is complete. Otherwise keep the trailing characters until another block arrives. At the end of the file, check the log format. Some formats allow a final line without a newline. Our thermometer's rule was a decision about its protocol.

</details>

**Two thermometers share one process. How much unfinished text should the program keep?**

<details>
<summary>Find the owner of the paper</summary>

Keep a separate tail for each independent stream. A digit from the roof has no business completing a number from the basement. If the inputs can be interleaved, associate each tail with the identity of its device.

</details>

The next time a program hands you a piece of data, ask who chose where it ends. On the roof, the person who chose the comma and the system that delivered the characters had quite different jobs. Our little reader works because it lets each of them do theirs.

[Next chapter — A cold morning in the basement](02-two-stations.md)
