# 0221 — A bigger sauna, and steam that is not a bag of balls

**Status:** implemented
**Date:** 2026-12-09

## Goal

Grow the sauna the ways it can grow, and stop the steam reading as
spheres.

## Why there is anything to fix

Jake, 2026-12-09: *the sauna could be bigger, the steam from both it and
the hot tub could be more realistic and less spherical.*

He is partly reacting to spec 0220, which cut the sauna from 3.4 across
to 2.7 an hour earlier to get it out of the stairwell's wall.

The steam was 26 balls. Each was squashed by the same amount in y and by
nothing at all in x or z, so every one of them was a sphere from any
angle, every one was axis aligned with the room, and 26 is few enough to
count.

## Behavior

**The sauna grows along z and up, which are the ways that are free.** It
cannot get wider: the slot between the stairwell's side wall and the
room's end wall is 3.0 and spec 0220 cut it to 2.7 to fit. Length and
height are pinned by nothing, so the floor went from 8.1 square metres to
13 and the headroom from 2.1 to 2.4.

`SAUNA_AT` now carries neither number as a free one. The x is whatever
puts the box's far face on the room's end wall; the z is whatever puts
its near wall's outer face on the room's near end. Written as 1.7 and 2.0
they both happened to equal those, and both would have come apart here.

**The steam is 110 puffs where it was 26**, each a third of the volume
and under half as thick, each with three different radii rather than one,
and each turned so its long axis is not the room's. A single ellipsoid
with a hard silhouette reads as a ball; a hundred small ones at low alpha
read as a cloud.

**And the whole column leans, all of it the same way at once**, by
`PUFF_LEANS`, with the way swinging slowly. A column that only spreads
outwards is a fountain. The thing that reads as air moving is every puff
going the same way, and the slow swing is what stops that being a
conveyor belt.

The sauna's fug got the three radii and the turn as well, since it is the
other half of what Jake was looking at.

## Acceptance criteria

- no puff is a disc, and none has the room's own axes — `spa::tests::no_puff_is_a_disc`

  Renamed with the claim when the puffs stopped being spheres and became
  quads turned to the eye. The test holds both halves of the line above:
  none is as tall as it is wide, and none is turned off the eye.

- the steam still rises off the foam and fades, and is still the same at the same moment — `spa::tests::the_steam_rises_and_fades`
- the sauna still fills from the ceiling down — `spa::tests::the_sauna_fills_from_the_ceiling_down`
- the sauna still fits its slot with nothing inside a wall — `spa::tests::nothing_of_the_sauna_stands_in_a_wall`
- and you can still walk into it — `spa::tests::you_can_walk_into_the_sauna`
- the ribs still clear its roof, which went up 30 cm — `spa::tests::the_ribs_clear_the_sauna`

## Out of scope

- The width, which is the stairwell's to give. Moving the sauna somewhere
  it can be wider is a placement question and Jake's to answer.
- `PUFF_MOST`, which is set at 0.020 by the arithmetic of what 110 small
  puffs come to against what 26 big ones did, and then by eye. It is a
  dial, not a finding.
- The white thing Jake reported in the same message, which I could not
  reproduce: see the note in his thread rather than a spec.
