# 0260 — Every floor has a roof over it

**Status:** implemented
**Date:** 2026-12-10

## Goal

Ask the question from the floor up, so the next missing pane is found by
a test rather than by Jake flying through it.

## Why there is anything to fix

Two roof faults in one evening, and the test written for the first did
not catch the second.

0256's test starts at the lids and asks whether each is solid. So it can
only ever hold the roof it is handed: it passed while Jake flew out
through the one lid that was not handed to it, and 0257 had to go back
and add the hole as a special case. A test that walks the panes cannot
find a pane that is not there.

The body is on a floor, not on a lid. Somewhere you can stand with
nothing over your head is the way out, whichever list the roof was
supposed to be on, and that is the question worth asking.

## Behavior

Every floor of the building, the room over the nook and the back room is
sampled on a grid, and each sample requires a solid box above it at least
as thick as a slab.

Run against 0256's roof, it fails at the well, which is the fault Jake
reported. Run with no roof solid at all, it fails in the hall.

## Acceptance criteria

- every floor in the building has a roof over it — `room::tests::every_floor_in_the_building_has_a_roof_over_it`
- every lid is solid, and the well has a lid of its own over it — `room::tests::nothing_the_roof_covers_is_open_overhead`

## What this does not prove

The three floor sources are named in the test rather than derived,
because each is a `pub fn` in its own module and there is no list of them
anywhere else to read. A fourth storey added without a line here is a
storey this does not check. That is the weakness and it is written into
the test as well as here.

## Out of scope

- A fill that proves a body cannot reach the outside at all. This asks
  about standing room under an open sky, which is what both faults were.
