# 0401 Cloth rests clear of what it lies on

**Status:** implemented
**Date:** 2026-12-31

## Goal

A cloak pooled on a bench reads as cloth on a plank, not as a stripe of
speckle that changes every time you take a step.

## Behavior

Spec 0400 laid a seated cloak's hem on the seat. Measured at Jake's own
camera, that worked: nothing of the figure reaches below the bench top.
The torso's foot is 15 millimetres above it, the lowest arm 74, and the
hem exactly on it.

Exactly on it is the fault. The hem is a wide flat sheet and the bench's
top is a wide flat face, and laying one on the other put both in the
same plane with both on show. Two exposed faces in one plane speckle as
the camera moves, which this building has now done eight times, and in
this disguise it reads as the cloth going in and out of the plank.

So the cloth comes to rest `CLOAK_RESTS` above what it is lying on, six
millimetres, which is a fold of wool's own thickness and under half the
13 of `CLOAK_CLOTH`. It is in metres and divided by the body's height
before it is added, since `rests_on` is in the cloak's own frame.

This is the one case where getting a height exactly right is the thing
that breaks it. A surface that something is resting *on* wants to be a
hair above, never level, and the test that proved the cloth was not
below the plank passed just as happily with it in the plank's plane:
the check had `worst` starting at nought, so cloth that never reached
the seat reported the same `0.0000` as cloth lying flat in it. It
starts at `f32::MIN` now and the bar is a clearance rather than a floor.

## Acceptance criteria

- A seated cloak's hem comes to rest above the plank and never level
  with it, over 60 builds, 7 poses and 5 winds. —
  `people::tests::a_seated_cloak_does_not_hang_through_the_bench`
- A gust still lifts the resting hem, so the rest is a floor and not a
  pin. — the second half of the same test

### Verified by hand

- The pooled hem does not speckle against the bench as you walk past.
  Run `./stand --pose "-2207.17 2161.37 28.00 2162.71 183.1 -16.8 917.4"`
  and walk the length of the bench.

## Out of scope

Cloth against anything but a flat height. A hem over a bench's edge, a
post or a door jamb is still cut by one number, as spec 0400 left it.
