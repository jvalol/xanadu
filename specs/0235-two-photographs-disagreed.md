# 0235 — Two photographs disagreed

**Status:** implemented
**Date:** 2026-12-09

## Goal

Put the foam's brightness back up, to Jake's number.

## Why there is anything to fix

Spec 0233 halved it an hour earlier, measured against his close daylit
photograph where foam sits at 0.60 of the open water beside it.

The photograph was the wrong one. It is a pool at noon whose surface is a
mirror, so the foam on it is darker than the water it floats on. These baths
are dim and lamp-lit, and his night photograph of the same evening, taken close
to the water, has the foam as the brightest thing in the frame. At a half, seen
from low down, spec 0234's new relief read as wet gravel.

The measurement was sound and the reference was wrong. No measurement of a pool
at noon says what a tub under lamps should look like.

## Behavior

`FOAM_LIT` at three quarters, `SKIN_GLOW` at 0.40, both Jake's call of
2026-12-09 when shown the two.

**Which is past white, so the crust does give off a little light of its own.**
That is the thing spec 0233 set out to stop, and it is his to decide. What is
still worth holding is the distance: `aim::FOAM` whole is more than half again
past white, which is a lamp, where a quarter past is a bright wet surface. The
test is a bound now and not a ban, and it still fails at the old value.

## Acceptance criteria

- the crust barely lights itself — `spa::tests::the_crust_is_lit_and_barely_lights_itself`

## Out of scope

- Reading the ratio off the night photograph the way spec 0233 read it off the
  daylit one. There is no open water in it to measure against.
