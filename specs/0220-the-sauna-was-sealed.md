# 0220 — The sauna was sealed, and built through a wall

**Status:** implemented
**Date:** 2026-12-09

## Goal

Make the sauna fit the slot it stands in, and open its door onto the room.

## Why there is anything to fix

Jake, 2026-12-09, from across the baths: *this box is clipping through.*

Two faults, one cause. The sauna is 3.4 across and the slot it stands in,
between the stairwell's side wall and the room's end wall, is 3.0. So:

- its two long walls stood 15 cm inside the stairwell's
- its roof stood 15 cm inside both that and the room's end wall
- its benches stood 9 cm inside the stairwell's

Eight overlaps, every one of them exactly one timber thick, which is the
shape of a number used in one place and not in the other.

And the fourth wall, the one with the doorway, was built on the far side:
`hi.x + wall * 0.5`, where `hi.x` is the room's end wall. Both jambs stood
inside that wall and the doorway opened onto it. **The sauna could not be
entered at all.** A body walked at it from four metres away stopped
outside and stayed there for fourteen seconds.

`the_sauna_has_a_door_you_fit_through` was green throughout. It reads the
gap between the jambs and never asks what is on the other side of it,
which is the pool's steps again: every rise legal, the whole flight one
block you could not climb.

## Behavior

`SAUNA.x` is 2.7, which leaves 15 cm between its timber and the
stairwell's wall. `SAUNA_AT.x` is written as `SAUNA.x * 0.5` rather than
as the figure that happened to equal it, so the box's far face stays on
the room's end wall when the width changes.

The doorway is on the `+z` face, which is the only side that opens into
the room: the far side is the room's end wall and the near side is 15 cm
off the stairwell's.

No timber on the far side at all. The room's end wall is that side, and a
wall built there is a second wall in one place.

The roof oversails the three sides it has and stops dead at the room's
wall on the fourth.

`spa::stove_at` names where the stove stands, once. It was written where
the stove is built and again in `stove_lamp`, so moving it to the door's
own corner would have left its fire burning in the opposite one.

## Acceptance criteria

- nothing of the sauna stands inside a wall — `spa::tests::nothing_of_the_sauna_stands_in_a_wall`
- and you can walk into it, with the back wall stopping a walk aimed through it — `spa::tests::you_can_walk_into_the_sauna`
- the glass still fills the doorway when it is shut — `spa::tests::the_glass_fills_the_doorway_when_it_is_shut`
- and still swings clear of it — `spa::tests::the_glass_swings_out_of_the_way`
- the stove's lamp is still in the sauna — `spa::tests::the_sauna_fills_from_the_ceiling_down`

## Out of scope

- `the_sauna_has_a_door_you_fit_through`, which stays as it is. It
  measures the opening and that is a fair thing to measure; what was
  missing was a test that walks, and there is one now.
- The stairwell, which is where it is. It has a footprint, a hole through
  the ceiling and a shaft around it, and moving it is three faults in a
  day.
