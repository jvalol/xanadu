# 0416 The glitter comes up and goes out

**Status:** implemented; the far end of it was reversed on 2027-01-01
by [0421](0421-the-glitter-lingers-on-the-head.md), which has the
glitter settle onto a resting head instead of going out. What is held
here, that nothing jumps at either end of the lay, is unchanged: both
ends just meet something other than nothing now. The test is renamed
with it.
**Date:** 2026-12-31

## Goal

Jake, off a clip of a span landing: *the last half second or so isn't
smooth. Everything up until it is good, but then it snaps to a landing.
There should be a smooth transition.*

## Behavior

Spec 0412 hangs a cloud on the deck's growing edge while a span winds
out, and `laying` answers yes or no. The cloud was drawn on that answer,
so the whole of it arrived in one frame and left in one.

The deck itself was never the problem. `winding` brakes on a square root
and arrives at no speed, which is spec 0352's doing and is smooth. It
was only ever the light that snapped.

So the glitter comes up over `PUFF_FADES` of the lay and goes out over
the same at the other end, on a smoothstep so there is no corner where
the fade itself starts or stops. Both `cover` and `dense` are scaled by
it: thinned without being cleared is a haze that never quite goes, and
cleared without being thinned is a cloud with holes punched in it.

## What it measured

Jake's own clip, replayed, frame to frame over the two hundred
milliseconds either side of the landing, as the mean change across the
picture with the help plate left out:

| | before | after |
| --- | --- | --- |
| a fifth of a second before | 32.7 | 3.6 |
| across the landing | **42.2** | 4.7 |
| after | 3.0 | 3.0 |

Forty-two against a three that the frames on either side already sat
at, and then nothing moving at all: that is the snap, and it is the
light going out rather than the deck stopping.

## Acceptance criteria

- The glitter comes up from where the resting head left it, reaches its
  full thickness, and is still at full where the settle picks it up,
  without a step at either end or at the moment the lay ends. —
  `bridge::tests::the_glitter_comes_up_without_a_step`

### Verified by hand

- `./stand "-476.04 264.25 15.94 265.78 -97.4 7.7 31.4" --spans 2
  --owed 4 --walking`, Enter at the gantry, then ride and watch the
  span land.

## Out of scope

The gantry reloading. Measured at the gantry, the frame the lay ends on
still moves: the next piece appears in the sling whole, and the plate's
line changes under it. That is a second pop and it predates this, it is
only visible from the gantry itself, and Jake was riding when he
reported the snap.

Standing inside the glitter. While the first spans lay, the crane is
within the cloud's own reach, so working the gantry puts you inside it
and the picture washes. That is its own question about how big the patch
should be and is not a transition.
