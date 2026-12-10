# 0243 — The benches have legs

**Status:** implemented
**Date:** 2026-12-10

## Goal

Put posts under the sauna's seats, so they are furniture rather than boards
hanging off the walls.

## Why there is anything to fix

Jake, 2026-12-10: *give the benches legs.*

Spec 0242 took the sauna's seating from two slabs to six, which is six times
as much floating timber on show. A 5.6 m board with nothing under it reads as
a shelf, and the arcade's own note on this is older than the room: a box
stands in for exactly as long as it takes to write what it is standing in for.

## Behavior

Each seat gets a line of square posts cut from the same stock as the seat
itself, `LEG` by `LEG`, one roughly every `LEG_EVERY` along the run and
`LEG_END` in from each end, never fewer than two.

They stand under the seat's open edge rather than under its middle, set back
`LEG_SET` so the board oversails them. The oversail is the whole of why it
reads: it puts a shadow line under the front edge, which is what says the top
is a board and not a painted face.

The high tier's posts stand on the low tier, not on the floor. Both tiers have
the same footprint, so a post carried through to the floor would run through
the low seat. Standing it on that seat is how the thing is actually built, and
it lines the two up into one upright with a bench through the middle of it.

## Acceptance criteria

- every seat has legs under it, and every leg lands on the floor or a seat — `spa::tests::every_bench_has_legs_under_it`
- and none of them stands in a wall — `spa::tests::nothing_of_the_sauna_stands_in_a_wall`
- or in the stove — `spa::tests::the_benches_fit_in_the_sauna`
- and the gangway between them is still a gangway — `spa::tests::you_can_walk_the_length_of_the_sauna`

## Out of scope

- A back rail, an apron or a skirt. Posts were what was asked for and are
  what the room needed; the rest is a second piece of furniture.
- Legs anywhere else in the building. The nook's benches sit on the floor
  and have no gap to explain.
