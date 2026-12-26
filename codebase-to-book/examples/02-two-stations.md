# 2. A cold morning in the basement

[Previous chapter](01-readings.md)

We fitted the second thermometer. It works on its own. So does the first one. When we connect both, the basement occasionally reports a temperature of 18 degrees below zero.

Before we send somebody downstairs, here's the complete log of the incident. Each row records one delivery. The quotation marks show where the text begins and ends.

**Table 2.1. The order in which the readings reached our desk**

| Arrival | Source | Text |
|---|---|---|
| 1 | Roof | `"-"` |
| 2 | Basement | `"18,"` |
| 3 | Roof | `"7,"` |

Read just the rows from the roof. Now read just the row from the basement. Where did the minus sign go?

We have two plausible explanations. Perhaps the part of our program that turns text into integers is applying the sign to the wrong value. Or perhaps it received the wrong text in the first place. There's a convenient spot to look.

~~~text
(source, text) → separate → complete fields → int → temperatures
                                 ↑
                           inspect here
~~~

If the field already says `"-18"` at the arrow, we can leave the integer conversion alone.

## 2.1 Reproduce the mix-up

In an empty scratch directory, create `incident.py`. This deliberately faulty version keeps the splitting rule from [listing 1.2](01-readings.md#12-a-reader-with-a-very-short-memory) and prints what it knows after each delivery. Python lets us unpack the two parts of a pair directly into the loop variables `source` and `text`. We use `repr` to make an empty string visible.

**Experiment 2.1. Inspect the text before converting it**

<!-- experiment: incident.py -->

~~~python
events = [("roof", "-"), ("basement", "18,"), ("roof", "7,")]
pending = ""
for source, text in events:
    pieces = (pending + text).split(",")
    pending = pieces[-1]
    print(source, pieces[:-1], repr(pending))
~~~

Run the following command in the scratch directory. Try to predict the second row before reading the output.

<!-- run -->

~~~sh
python3 incident.py
~~~

<!-- stdout -->

~~~text
roof [] '-'
basement ['-18'] ''
roof ['7'] ''
~~~

The sign has crossed from one device to the other before we even call `int`. We can shrink the case to just the first two deliveries. The bug is visible the moment the basement receives somebody else's unfinished work. The last row tells us something extra. Both stations end up with plausible integers, so a check for malformed numbers would miss the mistake.

Now look for `source` in the calculation of `pieces`. It's missing. We went to the trouble of labelling every delivery and then used the label only when printing the result.

## 2.2 A piece of paper for each device

Back in the project from chapter 1, keep both existing files. We'll extend the reader without changing the behaviour of `temperatures`. The new function should accept deliveries in arrival order and give us a list of pairs in the order readings **finish**. In table 2.1 the basement finishes first.

**Your turn.** Design a test using those three deliveries. Call the function `by_station(events)`. Require the answer to contain the basement reading followed by the roof reading. Add a second test where the same device finishes two readings in one delivery. Decide what the pair for each completed number must contain. Try writing both checks before reading on.

<details>
<summary>A hint about the expected list</summary>

Each pair contains a station name and an integer. The input and output lists needn't have the same length. How many commas are in each example?

</details>

For the checkpoint, replace any practice version of these tests with the following listing. Create `test_stations.py` in the project root. We'll run it once the function exists.

**Listing 2.1. Hold the sender responsible for the completed value**

<!-- file: test_stations.py -->

~~~python
from readings import by_station

events = [("roof", "-"), ("basement", "18,"), ("roof", "7,")]
assert by_station(events) == [("basement", 18), ("roof", -7)]
assert by_station([("roof", "2,3,")]) == [("roof", 2), ("roof", 3)]
~~~

The first assertion catches a shared piece of paper. The second guards against a tempting shortcut. If we stored only the most recent *finished* value for each name, we'd lose the 2. The unfinished portion needs one slot per station. Finished readings need a place in the output for every occurrence.

### What happens the first time a name arrives?

A Python dictionary associates a key with a value. Here the key is the name on the delivery and the value is the text we're keeping for that name. We can start with an empty dictionary, written `{}`. The first time the roof sends us anything, there's no entry for it. What should we do about that missing key?

Open the Python 3.9 [dictionary methods](https://docs.python.org/3.9/library/stdtypes.html#dict.get) and find `get(key[, default])`. The square brackets in this description tell us the second argument is optional. They don't belong in the call. Look for the two outcomes. If the key exists we get its value. If it's absent we get the default, which is `None` when omitted. Our splitting function adds two strings. Feeding it `None` on the very first delivery would take us straight to a type error.

We already know the right starting value from chapter 1. A new station starts with an empty piece of paper. Asking for a default tells us what to read now. We still have to store the result of this delivery for the next one.

**Listing 2.2. Keep the unfinished text under its sender's name**

Append this function to `readings.py` below `temperatures`. Preserve the two empty lines before the definition.

<!-- append: readings.py -->

~~~python


def by_station(events):
    tails = {}
    values = []
    for source, text in events:
        fields, tail = separate(tails.get(source, ""), text)
        tails[source] = tail
        for field in fields:
            values.append((source, int(field)))
    for source, tail in tails.items():
        if tail:
            raise ValueError("unfinished reading from " + source)
    return values
~~~

Trace the first two rows of table 2.1 through the assignment to `tails[source]`. The first stores a minus sign under `"roof"`. The next looks up `"basement"`. That name is new, so the text joined to `"18,"` is empty. Writing back the basement's empty tail leaves the minus sign exactly where it belongs.

In `append((source, int(field)))` the inner parentheses around the pair matter. They make one item for the list. The outer parentheses belong to the method call. At the end, `items()` lets the last loop visit each stored name together with its unfinished text. An incomplete reading from *any* station means we reject the entire batch. That policy is worth questioning.

Run both test files from the project root. The shell runs the second command only when the first succeeds.

<!-- check: python3 test_readings.py && python3 test_stations.py -->

~~~sh
python3 test_readings.py && python3 test_stations.py
~~~

Both finish silently. If the first new assertion fails, check the value used as the dictionary key. If only the second fails, look at whether you append once per field or once per delivery.

## 2.3 Should one broken device silence the others?

Suppose the roof stops after sending its minus sign. The basement sent a complete reading. Our program still raises an exception instead of returning the basement's value. Is that fair?

If the caller is comparing simultaneous measurements from all stations, an incomplete batch can invalidate the comparison. A display of current temperatures has a different job. It could show the basement value while reporting the roof as unavailable. That interface would need a way to return successful readings and failures together. The choice belongs to the person who knows what a missing measurement means.

**Challenge.** Keep the existing batch policy. Devise a case where a station starts a number, another station sends a complete value, and the first sends no more digits. Verify which station is named in the error. Then change only the last delivery so both stations complete their readings. Use two earlier ideas, a deliberately awkward cut and a test that expects an exception.

<details>
<summary>One answer to try in a disposable copy</summary>

Copy `readings.py` to a fresh scratch directory. Create `batch.py` beside that copy with the following code and run `python3 batch.py` there.

~~~python
from readings import by_station

events = [("roof", "1"), ("basement", "8,"), ("roof", "")]
try:
    by_station(events)
except ValueError as error:
    assert str(error) == "unfinished reading from roof"
else:
    raise AssertionError("lost the unfinished roof reading")

events[-1] = ("roof", ",")
assert by_station(events) == [("basement", 8), ("roof", 1)]
~~~

Both checks finish silently. The empty delivery leaves the roof's digit waiting. A comma alone completes it. If the implementation checked only the most recent sender, a different interleaving could still slip through. Try putting the basement delivery last in the failing case.

</details>

Earlier we asked what must survive between reads. Now we know who owns it. When two users upload files at once, what identifier would you use to keep their unfinished data apart? A user's name sounds reasonable until the same person starts two uploads. The useful identity is the one that distinguishes independent histories.
