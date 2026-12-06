# 0174 The limb drowns the stars behind it

**Status:** superseded on 2026-12-06 by spec 0180, which turned the one dial back the other way: the limb gives the stars up again and the planet's face has its colour back. What is written below is the record of the limb having been asked for by name, and the cost of it measured before it was paid. The test it cites was renamed with the goal.
**Date:** 2026-12-05

## Goal

The brightest part of the planet's limb covers what is behind it, so the
stars stop showing through the rim from orbit.

## Why there is anything to fix

`DENSEST` carries a note saying it was tuned for exactly this, after an
earlier value left the limb covering four tenths. It was raised to 0.0069,
and that covers 0.808: a fifth of every star behind the rim comes through,
and from the moon's orbit you can count them across the blue. Jake, after
spec 0173 cut the shell finer: *now make the limb drown the stars*.

## Behaviour

`DENSEST` is 0.0193. At the brightest of the limb the air covers 0.990,
where it covered 0.808.

Measured on the frame it was asked about, the median star sitting on air
brighter than 0.20 keeps 0.136 of itself, where it kept 0.396.

**The constant reads 0.193 since 2026-12-05 and is the same air.** Spec
0179 found `thick` dividing by the lap where it meant the ruler, which made
the whole column grow with the lap, and the number above was chosen by eye
on the twenty kilometre world with that in it. Dividing by the ruler moved
the unit from per metre on the default world to per metre on the world the
column's height was written on, which is a factor of ten in the name and
none in the frame. Every measurement on this page stands.

**It does not touch the picture.** The air's row holds `thick(up) *
gain()`, and `gain` is one over `thick(0)`, so every texel is a share of
the ground's own thickness and none of them moves when `DENSEST` does. What
moves is the shell's own alpha, which is `DENSEST` times `aloft`. So the
eight-bit ceiling `THINS` lives under is not in play here.

## What it costs, which is the face

The limb and the face are one shell at two slants, so the ratio between
them is geometry: about twelve, being the path a grazing ray takes against
the path a vertical one takes through the same band of air. Nothing
separates them.

The air in front of the weather goes from 0.130 to 0.322. **0.28 is the
number Jake once rejected**, in `air_stops_at`'s own note, as weather you
cannot see. This puts it past that, knowingly, because the limb was asked
for by name and the limb is what the dial does. The number to turn is one
constant.

`THINS` is the only other lever and it is nearly flat. Holding the face at
0.130 and solving for the densest that keeps it there, the limb comes to
0.763 at `THINS` 1.5, 0.808 at 2.5, 0.853 at 4 and 0.889 at 6, and 6 is
past what the row's eight bits carry. Buying the limb that way is not
available.

## Acceptance criteria

- The brightest of the limb covers more than 0.99 from the moon's orbit. —
  `garden::tests::the_limb_drowns_the_stars_behind_it`
- The air in front of the weather covers less than 0.34, so the dial has a
  stop at the other end too. — the same test.

### Verified by hand

- The rim is solid and the stars are off it.

      /Users/jake/Developer/blitzkit-project/target/release/xanadu --orbit \
        --seed 123124 --radius 213451 --day 40 --picture-to /tmp/limb.png \
        --picture-for 26

## Out of scope

**The view from the ground.** The air shell is only drawn when `aloft` is
over 0.01, which is to say from above its own top, so nothing standing in
the arcade sees any of this.

**The outer third of the limb.** Cover falls away from its peak at the
cloud deck's top: 0.87 at 0.70 of the way up, 0.23 at 0.85. Stars show
through there and should, that being air thin enough to be most of the way
to space already. What was wrong was stars on the bright blue.

**Lowering the cloud deck.** The peak sits exactly at `air_stops_at`
because that is where the column is cut, and a lower deck would put the
peak in denser air and raise it for nothing. That is a change to the
weather to fix the air, and it moves a number two other things read.
