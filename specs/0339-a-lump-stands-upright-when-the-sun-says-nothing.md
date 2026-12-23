# 0339 A lump stands upright when the sun says nothing

**Status:** implemented
**Date:** 2026-12-23

## Goal

The sun crosses behind a cloud without the cloud spinning.

## What Jake asked for

2026-12-23, on spec 0337 putting the cloud in front of the sun: *I like the
sun behind the clouds, but as it passes behind them they twirl
unnaturally.*

## Why they twirled

A lump is a billboard. It is turned to face the eye, and then rolled about
that facing so its local `+x` points at the sun, because the mottling in its
picture is written from `+x` and the roll is what keeps the light on the
sun's side.

That roll was the sun with the eye's own line taken out of it:

    right = (sunward - look * sunward.dot(look)).normalize_or(..)

Which is well defined everywhere except where it matters. As the sun crosses
the line from the eye through the lump, what is left of it after the
subtraction goes to nothing, and the direction of nothing is whatever
survived the rounding. The lump's roll swings through a half turn in a frame
or two.

The fault is a rate, not a value. Every frame of it is perfectly well
defined; it is the step between two of them that is wrong.

## What it does instead

The roll is an angle off upright rather than a frame built from the sun.
Upright is the way out of the world under the lump, with the facing taken
out, which is steady while the sun moves. The sun's own angle in that plane
is measured and then eased to nothing over `PUFF_SUN_SAYS`, the sine of the
angle between the sun and the eye's line.

Nought is the one answer that does not move while the sun crosses, and it is
also the honest one: there is no sun side to point at when the sun is
directly behind the lump.

`PUFF_SUN_SAYS` is a sixth, about ten degrees. Inside that the sun is behind
nearly the whole of a lump whichever way it is rolled, so what the roll is
doing there is not visible; outside it the lump rolls to the sun exactly as
before.

## Criteria

- a lump turns less than a degree a step as the sun crosses behind it, where it turned 32 without the easing — `tests::a_lump_does_not_spin_as_the_sun_crosses_behind_it`
- and away from that line it still points at the sun — `tests::a_lump_well_away_from_the_sun_s_line_still_rolls_to_it`
