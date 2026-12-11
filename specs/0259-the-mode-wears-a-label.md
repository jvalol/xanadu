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

The flag stays as the value for two of the three: it answers the question
that comes after which mode this is, which is how to start a run this way
without pressing anything.

The walk says `walking`. Jake, reading the three lines: change afoot to
walking. `--afoot` is the flag for taking a flight back off, which is a
thing you say to `./stand` and not a thing you are, so it was the one
place the flag was not already the word for the thing.

## Acceptance criteria

- the line names the mode and carries a label — `tests::g_walks_the_three_ways_of_getting_about_and_comes_back`
- the pose line is still the line `--pose` takes — `tests::the_plate_says_what_pose_takes`

## Out of scope

- Words in place of the other two flags. `--fly` and `--god` are already
  the words for the thing, so a label spelling them out would say the same
  thing twice and lose what to type.
