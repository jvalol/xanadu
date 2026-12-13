# 0288: A roof stops a flight

**Status:** implemented
**Date:** 2026-12-13

Jake, from a clip taken in the dark under one: *while in fly the roofs
shouldn't be penetrable.*

`Going::Flying` has been documented as "flying, stopped by what it meets"
since spec 0258, and `Going::Godly` is the one that goes through things.
The village's roofs were simply never in the list. Fly up out of a cabin
and you pass the ceiling, come out under the tiles, and land on the lid
with a shingled plane filling the screen.

## A gable is two planes and the walk only knows boxes

The colliders out here are axis-aligned boxes carried onto the globe by
one shared rotation, per spec 0136, so a plane leaning at forty degrees
cannot be one of them. A staircase can. `village::roof_solid` cuts each
roof into twelve steps from the eaves to the ridge.

Each step is cut to the narrow end of its own band, so the stair is
strictly inside the roof. The other way round the steps poke out through
the tiles and stop you in open air a hand above them, which is worse than
going through: a wall nobody can see is not a wall, it is a fault. The
cost is sinking up to one step's run under the tiles before stopping, and
on the widest roof here that is under a sixth of a metre.

## The treads reach down to the eaves

The first build stood each tread on the one below, which is a stair with a
gap under every tread. The body is a sphere of nine tenths against a tread
of three tenths: pressed down on one it finds the riser instead of the
top, slides off it, and drops into the gap. Measured, a body flown
straight down at a roof fell the whole way to the third floor, slowing as
it went, which is what a sphere squeezing diagonally through a staircase
looks like from outside.

Boxes that reach the eaves are the same stepped prism seen from outside
and solid underneath. What is left is sliding from tread to tread down the
slope, which is what a roof does.

## Above the eaves was the wrong line to hold

The test first asked that a body flown down at a roof never ends up below
the eaves, and it passed with the roofs taken out again. What catches a
body that has gone through the tiles is the ceiling slab, and the top of
that slab is the eaves exactly. The whole of what was enterable is the
roof's own void, which is the whole of what Jake's clip is a picture of,
so the line is the slope itself: the body's eye finishes over the tiles at
the place it came down.

A body no longer over the building is not asked about. Pressed down on a
slope it slides, which is the point of a roof, and from the outer quarter
it slides off the edge and falls down the outside of the wall. That is not
flying through anything.

## The arcade wears the same stair

The building's own roofs had the same hole and `roof::stepped` is where
the stepping lives, so the village builds a `roof::Roof` and calls it
rather than keeping a second opinion about how closely a stair follows a
slope.

The two are not the same wiring, which is why they have a test each. The
village's roofs go in through `village::solid_flat`, where the arcade's
are added to `standing_on` directly: `room::solid` is the building's own
plan, which is what every measurement of its size reads, and an outline
has no roof on it.

## Verified by hand

    /Users/jake/Developer/blitzkit-project/stand -110.39 4.17 -26.89 5.72 84.7 -11.5 890.2 --day 1200

## Tests

- `village::tests::a_roof_cannot_be_flown_into`
- `tests::a_roof_of_the_arcade_cannot_be_flown_into`
