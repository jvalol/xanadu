# 0263 — The net moves every frame

**Status:** implemented
**Date:** 2026-12-11

## Goal

The caustic on the baths' walls moves on every frame rather than ten times
a second, and what lands on the tile is the live part of it rather than its
faded tail.

## Why there is anything to fix

Jake, 2026-12-11, on a clip taken at the pool wall: *tile doesn't reflect
like that. and even if it did the movement is jerky.* Two faults, and they
are unrelated.

**The movement.** Filmed four seconds at his own position and read once the
room had settled, the tiled wall changed by exactly 0.000 levels a pixel on
five frames in six and then by 1.47 on the sixth. Nothing else in that view
moved at all, so the caustic was the only thing on screen and it was a
slideshow. The period is `CUT_EVERY[CUT_CAUSTIC]`, which spec 0249 set to
six when it put every rebuild on a rotation to keep two of them off the
same frame.

A first measurement of the same wall over the film's first second showed a
smooth ramp with no period in it, and freezing the caustic altogether
changed nothing. Both readings were the room settling after the pose jump,
not the wall: the pool fills and the crust forms over the first seconds of
a run, and that swamped the signal. The reading above is from frames 200 on.

**The look.** The picture itself is a proper net of thin curved threads
with dark between them, and it was never reaching the tile. The sheet runs
from the floor up `CAUSTIC_UP`, which was 2.6 m, and fades as `v^1.5` with
full strength at the foot and nothing at the top. The tiled band starts
above the dado, at `DADO` 1.5 plus `BAND` 0.13. So at the bottom of the
tile the net had already dropped to 23 per cent and it was gone by 2.6 m:
everything visible on the tile was the dimmest fifth of the picture, which
is the wash under the threads with the threads nearly washed out of it.

That is spec 0236's own fix holding too hard. The sheet was dropped to the
floor because the first build based it on the water and spent its brightest
band behind the coping. It then spent that band behind the dado instead.

And the scale compounded it. `CAUSTIC_TILE` 9.7 m across `CAUSTIC_GRAIN` 9
makes one cell of the net 1.078 m wide on the wall, so a thread seen from a
few metres away is a ribbon.

## Behavior

The caustic is painted in row runs over `crews()` threads, the way
[`foam_face`] already is and the crust has been since spec 0261. That took
it from 1.83 ms to about a quarter of one, and at that price it leaves the
rotation and is cut on every frame beside the crust.

Two clocks are every frame now and the other two share what is left: the
lumps on even frames and the face on odd ones. So at most three cut
together, and the dearest three are 1.9 plus 2.5 plus a quarter, which is
4.7 ms against the 6.28 that spec 0251 measured and that put the one-cut-a-
frame rule in.

`CAUSTIC_UP` goes from 2.6 to 3.6, which clears the cornice at 3.83 and the
lid at 4.0, so the whole tiled band carries the net and it fades out near
the top of the wall rather than a third of the way up it.

`CAUSTIC_GRAIN` goes from 9 to 18, which halves a cell to 0.54 m and gives
about fourteen texels to one, so the threads read as threads.

## Acceptance criteria

- the crust and the caustic are cut on every frame, and never more than one of the other two beside them — `spa::tests::the_crust_and_the_caustic_are_cut_every_frame`
- nothing falls behind on any clock — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`
- the net is alive rather than a still picture — `spa::caustics::the_net_is_never_the_same_twice`
- the baths still draw as the baths — `tests::the_baths_are_drawn`

## Out of scope

The foam's own grain is still painted ten times a second on `CUT_FACE`. It
sits on the water rather than on a wall, under the crust's own movement,
and nobody has called it jerky.

Whether the net is now too busy. Jake, 2026-12-09, on an earlier round:
*the walls are doing too much.* The wash under the threads is unchanged at
`CAUSTIC_WASH` 0.42, which is what that round added, but the thread count
in view has roughly doubled and only he can say.
