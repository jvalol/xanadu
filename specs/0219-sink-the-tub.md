# 0219 — Sink the tub

**Status:** implemented
**Date:** 2026-12-09

## Goal

Put the hot tub in the floor, like the pool.

## Why there is anything to fix

Jake, 2026-12-09: *it might be easier for a lot of reasons if the tub was
below ground like the pool.* It was, and the picture is the argument: what
stood there was a cedar shell three metres of blank wall from anywhere in
the room, with four unfinished stubs round its foot.

It also cost more than it looked. The shell could only be lit from
outside by a line of lamps of its own, because every lamp in the tub
faces in, so spec 0214 put nineteen point lights round it against an
engine budget of 128. Sunk, those are nothing. And spec 0218 had just
finished holding the engine's rectangular water inside the shell's turned
corners by hand; sunk and square, there is nothing to hold.

## Behavior

The water surface sits `TUB_FREEBOARD` under the floor. The basin is
`TUB_DEEP` deep, which went from 0.42 to 0.95: four tenths of a metre was
a hot tub when it stood half a metre proud, and sunk it is a puddle you
stand in to the shin.

`spa::cedar` builds the basin instead of the shell: its floor, the four
sides of the hole stopping at the underside of the floor slab, a seat
round all four sides at `TUB_SEAT`, a flight of five treads, and a tiled
border laid on the floor rather than in it.

`spa::floors` cuts the floor round two holes instead of one, through a
written-out `cut_out` rather than the pool's four slabs spelled where
they are used.

**Square, where the shell was turned.** Spec 0206 turned the corners on a
radius of 4.2. The floor is built of boxes, and a rounded hole in one
needs a collar mesh over a square cut with a staircase of boxes to stand
on. Asked, Jake chose to sink it square now and decide about the turn
after walking it. `TUB_ROUND`, `TUB_CORNER_STEPS`, `corner_boxes`,
`corners_mesh`, `corners_band_mesh` and `turned_ring` are gone with it.

**Five risers and not one tread.** `blitzkit::reach::STEP` is a quarter of
a metre. The first build had one tread at 0.72 and the seat at 0.45 for
the rest, and the walking test sat on the basin floor for twelve seconds.

**One lip and not two.** This briefly carried both a `TUB_FREEBOARD` and a
`TUB_RIM`, on the reasoning that how a sunk bath looks and whether the
floor stays dry are two questions. The engine had already answered it:
`Water::rises_to` asks for *how far the still surface sits below the lip*.
One lip, one number.

## Acceptance criteria

- you can get down into the tub and back out of it — `spa::tests::you_can_climb_into_the_tub`
- the tub is its own basin, clear of the pool and shallower than it — `spa::tests::the_tub_is_its_own_pool`
- ten minutes of jets is no worse than the first half minute — `spa::tests::the_tub_settles_rather_than_building_up`
- the border rings the lip at one height and stands on the floor — `spa::tests::the_border_rings_the_tub_at_one_height_and_stands_on_the_floor`
- the crust never stands higher than the lip it sits in — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`
- no water hangs over the tub, held against a sheet made too big on purpose — `spa::tests::no_water_hangs_over_the_tub`

## What this takes out

`spa::tub_wash`, `TUB_WASH_LIT`, `TUB_WASH_RANGE`, `TUB_WASH_STEP`,
`TUB_WASH_OUT`, `TUB_WASH_DOWN`, and the test that held them, which was
called the_tub_is_lit_from_outside_its_own_shell and is named here without
backticks because it does not exist and `check-specs` reads a citation as a
claim. All of it was
[0214](0214-light-the-tub-for-its-size.md)'s, written that morning to put
light on three metres of blank cedar standing in the room. Sinking the tub
took the cedar away, so the lamps had nothing to stand outside of.

Written down here afterwards, on 2026-12-11. The removal was right and the
record of it was missing: 0214 went on naming a test that no longer
existed, and nothing said so because its Status line read "done".

## Out of scope

- The turned corners, which Jake deferred rather than dropped.
  `spa::hold_water_in_the_tub` stays for them: the water is square and the
  tub is square, so it moves nothing today, and the test's control is an
  oversized sheet rather than the tub as built.
- The handrails, which still arc as they did over a tub that stood proud
  and now read as two unlit black arches over the water.
- The deck round both baths, which is nearly black. The nineteen lamps
  that lit the shell were also what lit the floor beside it.
