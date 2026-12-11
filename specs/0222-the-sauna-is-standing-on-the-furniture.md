# 0222 — The sauna is standing on the furniture

**Status:** implemented
**Date:** 2026-12-09

## Goal

Stop the baths being drawn inside the sauna.

## Why there is anything to fix

Jake, 2026-12-09, standing in the sauna: *clipping in the sauna.*

A stone slab lay through the lower timber bench, with a leg under it and a
pier running floor to ceiling past the roof. All of it is the baths' own
fittings, drawn where the sauna now is.

**The room's end wall is the sauna's fourth wall.** Spec 0220 built it that
way to fit the slot at all, so the sauna has no timber on that side. That
makes everything standing proud of that wall stand inside the sauna, and
the wall is articulated: a dado, a band over it, a cornice, piers every few
metres, and sconces between them.

The seat was worse and older. `SEAT` was 2.6 long, written when the run
from the doorway ended in an empty corner. The sauna has been in that
corner since spec 0201 and 1.46 metres of stone bench was inside it. The
length was right once and was never asked again; spec 0221 made the sauna
longer and nothing noticed.

## Behavior

**The seat's length is the gap, not a figure.** It runs from the doorway's
edge to the sauna's near timber, both read from the things themselves, so
neither can be moved into the other again. That leaves 1.09 metres where
there were 2.6.

**A pier inside the sauna is left out**, since a pier is short and there is
nothing to carry past it.

**The dado, its band and the cornice are cut instead**, because they run
the whole wall and have to come out the other side. The same shape as the
floor's border, which already steps round the sauna, and as `floors`
cutting the tub's hole in spec 0219.

**A sconce inside the sauna is left out**, and `lamps` comes off `sconces`,
so its light goes with it and there is nothing to remember.

## Acceptance criteria

- nothing the baths draw stands inside the sauna — `spa::tests::nothing_of_the_baths_stands_in_the_sauna`
- and the seat is still long enough to sit on, so the test above cannot be passed by deleting it — `spa::tests::the_seat_is_long_enough_to_sit_on`
- the sauna's own pieces still stand in no wall, and you can still walk in — `spa::tests::nothing_of_the_sauna_stands_in_a_wall`, `spa::tests::you_can_walk_into_the_sauna`

## Out of scope

- Where the seat ought to be. A 1.09 metre bench between a doorway and a
  sauna is what the wall has room for; putting the room's seating on a
  wall with more of it is a layout question and Jake's.
- The sauna's width, still 2.7 and still the stairwell's to give.
