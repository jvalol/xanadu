# 0417 The glitter is for watching from the road

**Status:** superseded on 2027-01-01, within the hour, by
[0419](0419-a-metre-of-the-glitter-is-nearly-clear.md). Jake, on what is
written below once it was standing: *we lost the sparkles that made it
beautiful. In the commit prior they were nearly perfect.* The reading of
the fault holds and so does the arithmetic: the crane does work at the
growing edge and you are inside the cloud. What is wrong here is the
lever. The gantry is not only where you stand, it is where you stand to
watch, so turning the glitter off near the eye turns it off in the one
place it was built to be seen from. 0419 thins the cloud instead, which
separates the near reading from the far one rather than throwing both
away. The test cited below went out with the fade.
**Date:** 2027-01-01

## Goal

Jake, on seeing the gantry during a lay: *fix the glitter washing the
gantry.*

## Behavior

Spec 0412 hangs the glitter on the deck's growing edge. The crane works
at that edge, so on the early spans anyone standing at the gantry is
inside the cloud and the whole picture goes green.

Shrinking the patch does not fix that and cannot. However small it is,
the crane is at its middle.

So the glitter is a thing to watch from along the road, and it thins out
for whoever is standing in it: gone within `PUFF_TOO_NEAR` of the patch,
whole beyond `PUFF_SEEN_FROM`, smoothstepped between. `PUFF_TOO_NEAR` is
`PUFF_WIDE`, so it has finished going before the eye reaches the patch's
own edge rather than at the moment it crosses it.

Riding up behind the head you are hundreds of metres back and this never
touches you: replaying Jake's clip of a ride, the frames across the
landing come out **byte-identical** to the ones before this change. It
only reaches you as you arrive at the work, which is where there is
nothing left to watch from anyway.

## Acceptance criteria

- The glitter is gone for an eye at the growing edge, and whole for one
  down the road, without a step anywhere between. —
  `bridge::tests::the_glitter_is_gone_for_anyone_standing_in_it`

### Verified by hand

- `./stand "-476.04 264.25 15.94 265.78 -97.4 7.7 31.4" --spans 2
  --owed 4 --walking`, Enter, and stand at the gantry through the lay.

## Out of scope

What the patch looks like from a few hundred metres, which is where it
is now whole and where it reads as one pale lump rather than as
glitter. That is the same question `PUFF_DENSE` and `PUFF_COVER` were
already open on and it wants Jake's eye, not a number picked here.
