# 0339 The lump stands still and its light goes round

**Status:** implemented
**Date:** 2026-12-23

## Goal

Let the sun cross behind a cloud without the cloud turning fast as it goes.

## What Jake asked for

2026-12-23, over four rounds. *I like the sun behind the clouds, but as it
passes behind them they twirl unnaturally.* Then *the clouds still rotate.*
Then, narrowing it: *i didn't mean all rotation is bad, just weird when they
rotate rapidly while the sun goes behind them*, and *the sun keeps increasing
the rotation velocity of the clouds.* Then the answer itself: *can't you just
recalculate the cards lights as the sun moves behind them without necessitating
excessive rotation?*

## Why it happens

A lump is a flat card that turns to face the eye. Its picture is a dome lit
from local `+x`, and the way its lit side was put where the sun is was to spin
the card about the line from the eye through the lump.

How fast it must spin is the sun's own rate divided by the sine of how far the
sun stands off that line. The sun crosses this sky in twenty seconds, so that
rate is 18 degrees a second out in the open and climbs without bound as the sun
goes behind: 51 a second at 20 degrees off, 101 at 10, 1007 at one.

Two earlier answers are recorded here because both were wrong in ways worth
keeping. Easing the angle down made it fifty times worse, 144.2 degrees in a
frame against 63.3, because the angle comes out of `atan2` and wraps; that
commit is reverted. And no easing would have served: aiming a direction at a
point is a direction field on a disc that winds once round the middle, so every
continuous choice has somewhere it must turn.

## What it does instead

**The card stands still and the sun picks its picture.** `sky::puff_upright`
rolls a lump to where upright falls on the screen, which the sun does not move,
so the ragged outline stays where it was put. `sky::puff_faces` bakes each
outline lit every way round, and `sky::puff_light` says which of them a lump
wears. Nothing turns; the light goes round instead.

`PUFF_LIGHTS` is 64, a step of 5.6 degrees, because the step is what shows: one
step moves a lump by 6 levels at worst. At 16 it was 26, which is what Jake saw
as *clouds seem to sporadically pop in and out.* They are baked from one read
of the outline, since that read is what a face costs: 520 of them take 268
milliseconds where 512 read separately took 872.

Taking the nearest alone would step a whole bank of cloud together, so
`puff_light` shifts where each lump takes its step by its own seed.

**And the sun straight behind still says nothing.** The last picture of each
outline is flat, one shade all over at the mean of the lit ones over the same
outline, and a lump cross-fades to it over `PUFF_SUN_SAYS` as the sun nears the
eye's line. A bright rim round a dark middle is the truer picture of a backlit
cloud and was drawn here first, but a twenty-second day gives and takes that
look inside a second: measured on one frame of Elysium against no trade at all,
the rim moved 3.96% of the sky's pixels by more than twenty levels, 2.36% once
levelled, and 0.70% flat.

Blending the two pictures either side of the sun, rather than taking the
nearest, removes the step entirely and is not worth it: it is a second draw for
every lump in the sky, which took the mesh pass from 4.6 and 5.1 milliseconds
to 7.8 and 7.7 on the same frame, and it flattened the cloud from a brightness
spread of 30.18 to 29.21. Standing cards at 64 lights measure 30.80.

## Acceptance criteria

1. A lump's outline does not turn as the sun crosses:
   `sky::tests::a_lump_s_outline_does_not_turn_as_the_sun_crosses_the_sky`,
   under 0.001 degrees a frame against 180 for the roll it replaced.
2. Its light still goes round, and no bank of cloud steps together:
   `sky::tests::the_light_on_a_lump_goes_round_without_a_step_that_shows`,
   where no light jumps more than one picture and under half the lumps step
   in any one frame against all of them unscattered.
3. One step of that light is too small to see:
   `sky::tests::one_step_of_a_lump_s_light_is_too_small_to_see`, at most 10
   levels where a quarter turn moves 71. It fails at 16 lights, with 26.
4. Away from the sun a lump is still side-lit, so the flat face has not
   quietly taken the sky:
   `sky::tests::a_lump_well_away_from_the_sun_s_line_is_still_side_lit`.
