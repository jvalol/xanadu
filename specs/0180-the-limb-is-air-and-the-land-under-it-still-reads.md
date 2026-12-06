# 0180 The limb is air and the land under it still reads

**Status:** implemented
**Date:** 2026-12-06

## Goal

The air over the planet's face is thin enough that the ground keeps its
colour and its contrast, and the limb is whatever that leaves.

## Why there is anything to fix

Spec 0174 asked the limb to drown the stars behind the rim and said in its
own pages what that cost: the air in front of the weather going from 0.130
to 0.322, past a number Jake had already rejected once as weather you
cannot see. It was made knowingly, the limb having been asked for by name.

What it looks like from the moon's orbit is a planet behind frosted glass.
The published orbit clip was refreshed on top of it and Jake, with the old
clip beside the new one: *I feel like there is a middle ground that sits
better between the left and the right.* Then, when the limb was named as
what the middle ground gives up: *the stars don't have to be completely
blocked out.*

So the dial has been turned the other way, and the limb is what pays for it
this time. That is the same trade as 0174's read backwards, and it is here
as its own spec rather than as an edit to that one because the goal
reversed, not the implementation.

## Behaviour

`DENSEST` is 0.023, where it was 0.193.

**The limb is air and no longer a wall.** At the brightest part of it the
air covers 0.4233, at 0.600 of the way up, where it covered 0.990. A star
behind the rim keeps 57.7 per cent of itself.

**The face is what that buys.** The air in front of the weather covers
0.0454, where it covered 0.322. Measured across the patch of planet lit in
every rung of the ladder below, the luminance contrast goes from 0.176 to
0.334 and the blue cast halves, red minus blue running -51.4 where it ran
-98.4. The continents have their own colour again rather than a wash of the
air's.

**One number, read in shares.** `DENSEST` is per metre on the ruler since
spec 0179, so 0.023 here is 0.0023 in the units spec 0174's prose uses.
Nothing else moved.

**It does not touch the picture.** The air's row holds `thick(up) *
gain()`, and `gain` is one over `thick(0)`, so every texel is a share of
the ground's own thickness and none of them moves when `DENSEST` does. What
moves is the shell's own alpha, which is `DENSEST` times `aloft`.

## How 0.023 was chosen

A ladder of five rendered at the published orbit frame, `DENSEST` at
0.0069, 0.023, 0.069, 0.115 and 0.193, with everything else held. Jake
picked the second rung by eye. 0.069 is the air spec 0174 was turning away
from, so the choice landed thinner than the value that spec called not
enough, which is the measure of how much of the limb he was willing to give
back.

## Acceptance criteria

- The brightest of the limb covers more than 0.38, so there is still air to
  see at the rim. —
  `garden::tests::the_limb_is_air_and_the_land_under_it_still_reads`
- The air in front of the weather covers less than 0.06, which is the end
  the whole change was for. — the same test.

### Verified by hand

- Five renders of one frame, one constant apart, looked at side by side.

      /Users/jake/Developer/blitzkit-project/target/release/xanadu --orbit \
        --seed 123124 --radius 213451 --day 40 --picture-to /tmp/limb.png \
        --picture-for 26

## Out of scope

**Separating the limb from the face.** They are one shell at two slants, so
the ratio between them is geometry, about twelve, and `THINS` is the only
other lever and nearly flat. Spec 0174 measured that and the measurement
stands; this spec is the other end of the one dial it leaves.

**The view from the ground.** The air shell is only drawn where `aloft` is
over 0.01, so nothing standing in the arcade sees any of this, as in 0174.

**The step in a flown clip.** Flying down from orbit there is a visible
step in the frame, measured at the time as a mean of 0.827 against 0.687
between two rungs of a ladder of poses. It was put at the cirrus deck's own
height, and that placement was read off `--where`'s layer line, which spec
0179 has since found comparing a real height against a written one and
calling the whole descent space. The step is real. Where it sits is unknown
again, and finding it is its own piece of work.
