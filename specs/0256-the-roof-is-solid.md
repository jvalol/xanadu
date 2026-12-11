# 0256 — The roof is solid

**Status:** implemented
**Date:** 2026-12-10

## Goal

Stop flight going out through the top of the building.

## Why there is anything to fix

Jake, off a clip: flying but not god mode reveals the outside.

Spec 0138 made `--fly` stop at a wall and left `--god` as the flight
through whatever it meets. The roof was never a wall. Looking straight up
from where you stand in each room:

| the hall | nothing |
| the nook | nothing |
| the cellar | a slab at -0.45 to -0.15 |
| the baths | a slab at -3.60 to -3.30 |

Every other room is stopped overhead by its own ceiling slab. The hall and
the nook are lidded by `room::ceiling`, which is drawn and was not solid,
so flying up in either went through the roof and out over the building.

## Behavior

`Room::built` takes the lids as colliders. **Stood on the lid's own
underside rather than taken as drawn**: the lid is two centimetres and a
flier crosses that inside a frame, so what is drawn says where the stop is
and `THICK` says how much of a stop it takes to catch somebody.

The stairwell is already cut out of `ceiling`, so the way up stays open.

## What a roof uncovered

Closing the building changed what the engine's coplanar check counts as
indoors, and it immediately reported the gallery's floor and the back
room's floor sharing the plane at y nought over the 0.3 the back room's
floor laps west.

That lap is right and is walked on purpose: two floors at one height that
meet edge to edge stop you dead. It has never been drawn, which is what
keeps it from fighting, and `behind` does the same with `ground` and
`LAPS`. What was wrong was `the_engines_check_catches_the_lap_and_passes_what_ships`,
which swapped its own room's lap for the drawn floor and left the back
room's in. With no roof over the hall the engine threw that pair out as
out of doors before it was reported, so the hole in the test's model never
showed.

`back::floor_as_drawn` is now the one account of where that floor is laid.
The room draws off it and the check reads it.

**A parked room's hole goes with it.** The old imaginarium's stair stands
at z -3.21 and the well in the lid runs -13.70 to -9.50, so the roof caps
it. Spec 0063 parked that room; its test drops the roof the way it already
drops the glass.

## Acceptance criteria

- what the roof covers is solid above it, thickly enough to catch a flier — `room::tests::nothing_the_roof_covers_is_open_overhead`
- the whole building's colliders are the sum of what builds them, the roof included — `room::tests::you_cannot_walk_through_anything`
- what ships draws no lap, with both lapping floors taken as drawn — `behind::tests::the_engines_check_catches_the_lap_and_passes_what_ships`

## Out of scope

- `back::roofs` and `glass::lid`, the other two entries in `lids`. Those
  rooms are stopped by their own structure and nobody has reported flying
  through either.
