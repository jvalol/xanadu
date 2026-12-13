# 0259 — The mode wears a label

**Status:** implemented
**Date:** 2026-12-10

## Goal

Make the readout say which of the three ways of getting about you are in,
in a way you can read at a glance.

## Why there is anything to fix

Jake, having used 0258: it isn't clear from the text what mode i'm in.
Add a label somewhere.

0258 put the flag on the end of the height line, beside `asked_for`. So a
row of numbers ended in two flag-shaped words with nothing saying which of
them was the run's command line and which was the state the key had just
changed. The information was there and unreadable, which is the same as
not being there.

Two faults in one line, and only the second was the one named. The value
was not on a line of its own, and it had no label.

## Behavior

Its own line, first of the readout's, since it is the one being looked
for. The pose line keeps its place in effect because it is read by
pasting rather than by where it sits.

The value is a word: `walk`, `fly`, `god`. Jake's own, and the third
answer to this question in one evening.

## Acceptance criteria

- the line names the mode and carries a label — `tests::g_walks_the_three_ways_of_getting_about_and_comes_back`
- the pose line is still the line `--pose` takes — `tests::the_plate_says_what_pose_takes`

## What this said before, twice

The value was the flag that would have started a run in each mode, on the
argument that a flag is the command line coming back rather than copy, so
it needed nobody's approval, and that it told you what to type as well as
where you were. Jake struck `--walking` first: it is the flag for taking a
flight back off, which is a thing you say to `./stand` and not a thing you
are. Then he struck the other two. His words: there should be three
modes. walk, fly, god. walking was the wrong direction for the word.

Both arguments were about where the words came from rather than about
reading them. A label answers one question and this one answers which mode
you are in. The flags are unchanged and still start a run in any of the
three; they are not what this line is for.

That is the thing worth keeping out of three rounds on one line: reaching
for a string that needs no approval is reaching for the wrong string, and
the marker exists so that costs a message rather than a day.

## Out of scope

- Saying what to type on this line as well. It is a label.
