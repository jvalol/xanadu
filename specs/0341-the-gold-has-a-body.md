# 0341 The gold has a body

**Status:** implemented
**Date:** 2026-12-23

## Goal

Valhalla's cloud is a body of air like the weather, not five thousand two
hundred billboards. The billboards stay, behind `--painted`.

## Why

Jake: *valhalla's clouds should get the same volumetric treatment as the
rest of them.*

Spec 0297 built the gold out of billboards because that was what the
engine had. Spec 0340 gave the weather a body, and the gold was then the
one cloud in the world still made of cards. Engine spec 0157 is what makes
the second one affordable: the clouds of a frame are walked by one ray
rather than one march each.

## Behavior

**A bowl under the steading, banked up round its lip.** The shell's top
sits [`glory::BODY_UNDERFOOT`] under the yard, so you stand on the cloud
rather than in it, and its floor climbs [`glory::BODY_BANKS`] by the edge
of [`glory::BODY_REACH`], which is the wall. Spec 0297 asks for a floor
and a wall and no roof, and that is the three of them.

A level slab at the yard's own height is a lid, which is what the first
build of this was: from the landing the hall, the tree and the bridge all
went out at once in gold fog.

**It is its own light.** No sun is handed to it, so it glows at every
hour, which is spec 0298's argument and Jake's answer when asked again on
2026-12-23. Its colour is scaled so red sits a little over one and the
other two stay under, since a body sends back what it is handed and the
frame has nowhere above one to put it: at three quarters of [`glory::GOLD`]
the thing came out pale cream.

**It reads the weather's own field**, at [`glory::BODY_ACROSS`] metres a
turn and the weather's drift, because a shader binds the textures it was
built with.

**`--painted` brings the billboards back**, the same flag that brings back
the painted sky. One flag, because they are one decision.

## Acceptance criteria

- The body is a bowl and not a
  lid. — `glory::tests::the_body_is_a_bowl_and_not_a_lid`
- Its gold reaches the screen as
  gold. — `glory::tests::the_bodys_gold_is_light_that_is_still_gold`
- The gold still glows with no light on
  it. — `glory::tests::its_colour_is_light_and_not_paint`

### Verified by hand

- **From the landing.** The hall, the tree, the gate and the bridge are
  all clear, with gold banked round them and sky overhead.
- **From the field.** A gold mass at the top of the rainbow, lumpy and
  bounded, with no tiling showing across it.
- **What it costs**, against the billboards, three rounds interleaved:
  6.94 and 7.42 ms of work against 13.50 and 13.84, 96 draws against 124,
  and 1,842,592 triangles against 2,637,348.

## Out of scope

**A field of its own.** The gold reads the weather's, which is what makes
it one bind group and one march. A cloud wanting its own shape wants its
own volume, and that is a second pass however it is written.
