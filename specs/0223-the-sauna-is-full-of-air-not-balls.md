# 0223 — The sauna is full of air, not balls

**Status:** done
**Date:** 2026-12-09

## Goal

Make the steam you are standing in read as steam.

## Why there is anything to fix

Jake sent a picture from the bench, 2026-12-09, with no words. The whole
view was soft spheres.

Spec 0221 fixed this for the tub's steam, where you look at the column from
across a room. The sauna's fug is the same code and the opposite problem:
44 puffs up to 0.94 metres across, in a room 2.7 metres wide, with your
head inside them. No amount of making a sprite less spherical helps when
you are standing in it.

## Behavior

**A room full of steam takes the far wall away.** That is what the engine's
spec 0140 already does, and it had never been asked for indoors. The sauna
names its own air while the eye is inside it, off the same `steamy` the
puffs read, so the air thickens as the room fills and thins when the door
opens.

**The puffs stay, far fewer and far smaller**, for a little movement near
the stove. 12 of them, no wider than half a metre.

Two numbers are by eye and are dials, not findings: how much air there is
per metre, and what a metre of it lends. The haze blends towards the colour
rather than adding it, so a dim one puts the room out and a bright one
washes it flat grey. Both happened before the two in the file.

## What this does not fix

**The sauna is nearly black underneath.** With the air off, the view from
the bench reads a mean of 15.5 of 255 with a spread of 2: the 44 puffs were
doing the room's lighting. The air now does it instead, which is why the
numbers above are as high as they are. Whether the sauna should be lit is a
question for Jake and is not answered here.

## Acceptance criteria

- no puff of the fug is wide enough to read as furniture — `spa::tests::the_fug_is_no_longer_a_bag_of_balls`
- the air is the sauna's, and only while it is steamy — `spa::tests::the_saunas_air_is_only_inside_it_and_only_when_it_is_full`
- the tub's steam is unchanged — `spa::tests::no_puff_is_a_ball`, `spa::tests::the_steam_rises_and_fades`

## Out of scope

- The room's lighting, as above.
- The tub's steam, which is spec 0221's and is seen from outside.
