# 0386 The tub's water is lit rather than lighting itself

**Status:** implemented
**Date:** 2026-12-30

## Goal

The pool takes the colour of whatever is lighting the room and the hot tub
six metres away does not. Jake asked whether that was a reason or an
oversight. It was a reason, and the reason had outlived what it was for.

## Behavior

Both sheets of water go through the same call and differ in one argument:
the pool's glow is nought and the tub's was `spa::TUB_GLOW`, 0.30. A glow is
light a surface makes itself. It is added to the ambient before the colour
multiplies it, so a fixed amount of it swamps whatever the room is throwing,
and the tub came back the same pale blue under any light at all.

It had a glow because nothing else lit it. `spa::tub_lights` puts its lamps
at the freeboard down the two long walls with a reach of 4 metres, and spec
0201 took the tub to 18 metres across, so the middle of the water is nearly
nine from either wall and gets nothing. That is what spec 0205 was looking
at when the crust read as pack ice, and washing the water's colour out to
near grey hid it rather than fixing it.

So `spa::tub_water_lamps` hangs a grid of lamps in the water itself:
`TUB_WATER_STEP` apart, `TUB_WATER_DOWN` under the surface, reaching
`TUB_WATER_RANGE` at `TUB_WATER_LIT`. Thirty-six of them in a tub this size,
which costs nothing measurable. `TUB_GLOW` is nought.

**The depth is what stops the grid printing itself on the surface.** At the
first spacing tried, 4.5 apart and 22 cm down, each lamp was ten times
nearer the water directly over it than the water half a step away, and the
tub read as a row of spots. Eighty centimetres down, which is most of the
tub's 95, flattens that enough that the lit water reads as one sheet.

**And the water's own colour is the other half.** `aim::POOL_WATER` is
(0.05, 0.34, 0.86) and `aim::WATER_HOT` was (0.46, 0.58, 0.80), which is
near enough to grey that no light can make it colourful. Lighting the basin
without deepening the colour swapped one white source for another and left
the same wash. The colour is (0.10, 0.46, 0.62) now, picked by Jake off a
ladder of four rendered with the pool in the same frame.

**That pick moved a guard.** `the_tub_and_the_pool_hold_the_same_water`
reads the two as hues with the white taken out and allowed 0.20 a channel,
against a tub that reads 0.69 of its brightest where the pool reads 0.36. It
allows 0.40 now. The band was always a stand-in for Jake looking at the two
together, which is what he did here, so the band moved rather than the pick.
What it was written to catch it still catches: a green, a cyan and a red tub
are all outside 0.40.

## Acceptance criteria

- No part of the tub's water is out of reach of a lamp. — `spa::tests::no_part_of_the_tubs_water_is_out_of_reach_of_a_lamp`
- The water makes no light of its own, and something else lights it. — `spa::tests::the_tubs_water_makes_no_light_of_its_own`
- Every one of those lamps hangs under the surface and above the basin. — `spa::tests::every_lamp_of_the_tub_hangs_in_its_water`
- The widened hue band still refuses a tub that is a different liquid. — `spa::tests::a_green_tub_is_still_two_liquids`
- The tub and the pool still read as one water in two states. — `spa::tests::the_tub_and_the_pool_hold_the_same_water`
- The tub's water is held against a picture of it. — `tests::the_tub_is_drawn`

### Verified by hand

- The tub takes the room's colour and reads as water with foam on it rather
  than as pack ice or as a pale wash. — `--fly --god --pose "-20.88 -7.60 21.42 -6.05 -111.4 -10.6 14012.3" --record`
- Standing in it, the surface is one sheet rather than a row of spots. —
  `--fly --god --go tub --record`
- The grid costs nothing: 12.60 ms of work without it and 12.58 with, 95th
  15.69 against 15.71, worst 16.49 against 16.35, interleaved at the pose
  above with `--cost`.

**Nothing held the thing this changed.** The building's picture set has
thirty-odd references and none of them has the tub in it: `baths.png` stands
off one end of the pool and looks down its length, with the tub behind the
camera. The whole suite passed through a change that took the water from
pale grey to teal, hung thirty-six lamps in it and turned its glow off, and
not a pixel of any reference moved. `tests/rooms/tub.png` is that picture,
taken from `--go tub`, which works its camera out from `spa::tub` rather
than keeping coordinates of its own. Put the old colour back and it fails on
30.3% of its pixels while `the_baths_are_drawn` still passes, which is the
gap stated as a measurement.

## Out of scope

**Checking it at noon.** The baths has no window and `sky::indoors` is a
constant, so the same pose at noon and at dusk differs by zero pixels. A
note here said this wanted a daytime frame; Jake asked why, and the answer
was that it did not.

**The two rows down the long walls.** `spa::tub_lights` stays as it is. It
lights the tub's sides and its ledge, which is what it was for, and the grid
is about the water.

**The pool.** It never had a glow and does not get a grid. It is lit by the
room and by its own lamps in its walls, which is the arrangement this brings
the tub towards rather than away from.
