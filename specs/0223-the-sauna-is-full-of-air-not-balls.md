# 0223 — The steam was the only lit thing in the sauna

**Status:** implemented
**Date:** 2026-12-09

## Goal

Make the steam you are standing in read as steam.

## Why there is anything to fix

Jake sent a picture from the bench, 2026-12-09, with no words. The whole
view was soft spheres.

**The sauna had one lamp, on the stove, reaching 3.2 metres in a room whose
furthest corner from it is 5.2 away.** So the half of the sauna away from
the stove had no light on it at all: with the steam taken out, the view
from the bench reads a mean of 15 of 255 with a spread of 2, which is a
black card. Every puff of steam was therefore the only lit thing in the
picture, and a lit thing against nothing reads as its own shape however it
is shaped.

Spec 0221 fixed the same complaint for the tub's steam by changing the
puffs, and that worked because the pool room has light in it. Here it could
not.

## Behavior

**The stove lights the whole of its own room**, which is what the range is
now, and the far end gets the tail of the falloff rather than nothing.

**The fug's puffs are flat.** Lens-shaped and overlapping, they read as
layers of drift rather than as a bag of balls. Flatness is the property,
not size: a big flat drift is haze and a small round one is still a ball.

With the room lit, the view from Jake's own pose reads a mean of 31.4 with
a spread of 20, against 28.9 and 33 for the picture he sent.

## What was tried and taken back out

**The engine's own haze, spec 0140, named as the air inside the sauna.** It
is the obvious answer and it is wrong here. The shader mixes towards the
air's colour in linear space, so in a room at 0.006 the fog is brighter
than everything behind it: a twelfth of a percent per metre already doubled
the blacks, and every setting that was visible at all cost a third of the
picture's contrast. Measured on the lit room it still lifted p10 from 20 to
37 and took the spread from 20 down to 14.

A room needs light before it can have fog. Written down because the next
dark room will suggest the same fix.

## Acceptance criteria

- no puff of the fug has a shape you can walk round — `spa::tests::every_puff_of_the_fug_is_square_to_the_eye`
- the stove lights the far end of its own room — `spa::tests::the_stove_reaches_the_far_end_of_the_sauna`
- the tub's steam is unchanged — `spa::tests::no_puff_is_a_disc`, `spa::tests::the_steam_rises_and_fades`

## Out of scope

- How bright the sauna should be. The range is what reaches; `SAUNA_LIT` is
  untouched and is Jake's.
- The tub's steam, which is spec 0221's and is seen from outside.
