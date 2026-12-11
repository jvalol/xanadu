# 0257 — The roof has no pane missing

**Status:** implemented
**Date:** 2026-12-10

## Goal

Finish what 0256 started: close the building overhead.

## Why there is anything to fix

Jake, the same evening 0256 shipped: i cant get through the bookshelf but
i can get through the ceiling.

0256 made `room::ceiling` solid and left the other two entries in `lids`,
`back::roofs` and `glass::lid`, on the written grounds that nobody had
reported flying through either. That was a guess dressed as a reason and
it lasted about an hour.

The well is cut through the hall's lid on purpose, for the way up to the
room over the nook. So the hole 0256 left open on purpose leads straight
to the one lid 0256 left out, and flying up the stair goes through the
room above it and out over the building. **A roof with one pane missing is
a roof you fly through**, and the pane missing was the one the hole points
at.

## Behavior

`Room::built` takes `lids` rather than `ceiling`, so every lid the
building shows the sky is solid.

## Acceptance criteria

- every lid is solid, and the well under them has a lid of its own over it — `room::tests::nothing_the_roof_covers_is_open_overhead`
- the whole building's colliders are the sum of what builds them, every lid included — `room::tests::you_cannot_walk_through_anything`

## What was wrong with 0256's test

It read `ceiling`, so it held the lids it was given and said nothing about
the hole cut through them. A test that checks only the panes cannot find a
gap. Its second half now walks the well.

## Out of scope

- A fill that says the building is closed rather than a list of places
  checked by hand. The well was found by printing every square of the lid
  with nothing over it, and that sweep is worth keeping as a test one day.
