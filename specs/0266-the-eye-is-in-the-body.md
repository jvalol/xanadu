# 0266 — The eye is in the body

**Status:** implemented
**Date:** 2026-12-11

## Goal

Flying up to a ceiling leaves your eye under it.

## Why there is anything to fix

Jake, 2026-12-11, with a picture of the baths taken from under their
ceiling with the garden showing through it: *i can still see through the
ceiling from the pool hottub and spa room, probably elsewhere.*

His own readout had the whole of it. Body at -4.50, eye at -2.95, and
the baths' ceiling is at -3.60, which is `floor()` plus `TALL`. The body
had stopped exactly where it should: the flying body is a sphere of
`RADIUS`, 0.45, sitting on the feet, so its top is 0.90 up and
-4.50 + 0.90 is -3.60 to the centimetre. The eye sits at `EYE`, which is
1.55, so it was 0.65 m the other side of the slab.

So the flight was stopping and the camera was not in the body it stopped.
Nothing was wrong with the ceiling, the drawing or the collision: the
body being collided was two thirds the height of the one being looked
out of.

He was right about elsewhere. Flown straight up from all seventeen
landmarks, ten came out with the eye above the ceiling over them: the
cellar, the baths and its pool, tub, sauna and well, the back room, the
mirrors, the glass room and the hall.

## Behavior

`walk::flies` takes the eye height and slides two spheres, one on the
feet and one at the eye, keeping whichever moved less.

What wants colliding is a capsule from the feet to the eye, and
`move_and_slide_turned` slides a sphere. Two spheres is the cheap reading
of that capsule and it is right at both ends, which one sphere cannot be:
straight up into a ceiling the head stops first, and straight down onto a
floor the feet do, so the foot sphere cannot simply be moved up to the
eye.

The filter that gathers nearby boxes reaches the eye now as well, or the
head sphere would be swept against a list drawn around the feet.

## Acceptance criteria

- flying up until it stops leaves the eye under whatever is over you — `tests::flying_up_to_a_ceiling_leaves_your_eye_under_it`
- a flight is still stopped by a wall, still goes up, and still clears a wall it has risen above — `walk::tests::a_flight_is_stopped_by_what_it_meets`
- a body put down in any landmark stays where it is put — `tests::you_can_stand_in_every_landmark`

## Out of scope

The walk, which is unchanged and has the same gap between its sphere and
its eye. Nothing on foot gets its head near a ceiling in this building,
the lowest of which is 2.4 m over its own floor.

God mode, which goes through everything by `Going::godly` and does not
reach this code at all.

What the plate says when the clip key is pressed and nothing is being
recorded, which Jake reported in the same message and which needs words
rather than arithmetic.
