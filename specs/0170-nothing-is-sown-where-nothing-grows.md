# 0170 Nothing is sown where nothing grows

**Status:** implemented
**Date:** 2026-12-04

## Goal

The scatter asks what kind of ground it is standing on before it puts
anything there, so a wood is on land and a lily pad is on a pond rather than
on the open sea.

## Why there is anything to fix

`field::trees` and `field::cover` keep their work out of the building, out of
the village, off the bridge and out of the pond, and asked the world nothing
at all. `field::open` is the only question either of them put, and `open` is
about the building: it makes the field a half plane and says nothing about
the world that half plane is on.

On foot that could not go wrong. The field reaches `field::GROUND_REACH`
there, which is inside `land::homed`'s cap, and the cap is land whatever the
noise says. From the air the field reaches as far as you can see, and on a
twenty kilometre lap that is a bay. The first flight over one was a wood
standing in open water.

Jake, with a clip: *fix the trees in the sea*. Then, with a picture taken
from over the water after the trees were fixed: grass tufts and lily pads
standing in the same water the trees had left. `cover` asks the same question
and was not asking it either.

## Behavior

**`land::bears_plants` is a list of the kinds that do**, not of the kinds
that do not, so a ninth kind added later has to be thought about rather than
quietly growing trees. Grass, Forest, Desert and Vine bear plants. Shore is
the sand at the waterline, Rock is by its own account too steep to hold
anything, and Ice is both the frozen cap and a summit, sea ice and a glacier
being one answer here.

**`field::grows` asks it of a spot**, through `world::placed_on_the_ball`
and `world::up_on_the_ball`, and both `trees` and `cover` ask it at each
thing they are about to place. In `cover` it joins `open` rather than
replacing it, the two being different questions.

**It reads the ball whichever world this is**, rather than dispatching on
`world::round` the way a placement does. That is a trade and not tidiness:
the gate runs the suite flat and has no round pass, so a flag here would
leave the one thing worth holding, that the scatter asks at all, held by
nothing.

What the trade costs is a flat world that stops its trees at a coast it does
not draw. On foot nothing moves, `reaches` being `GROUND_REACH` there. Twenty
six metres up is enough to reach past the cap: `tests::the_horizon_is_drawn`
lost a band of trees along its far ridge and was blessed for it.

## Acceptance criteria

- No tree and no piece of cover is placed where nothing grows, over two
  thousand cells walked out from the building, with more than fifty of them
  bare so the walk reaches past the cap. — `field::tests::nothing_is_sown_where_nothing_grows`
- A cell still holds what it holds and nothing else, now that a cell far out
  can come back empty. — `field::tests::a_cell_is_itself_and_nothing_else`

### Verified by hand

- `./stand -271.42 -1.34 2.63 0.21 -97.0 -28.7 654.6 --god --sky fair`, from
  over the water, which is where both faults were reported. No wood and no
  tuft on open sea.

## Out of scope

**What grows where, beyond the kind.** A desert bears trees here, on the
grounds that a desert has scrub in it, and nothing thins the scatter by
rainfall or by height. A palm and a pine are the same tree.

**The flat world's coast.** It has one in the noise and does not draw it, and
this stops the trees at it. Either drawing the coast or dispatching on the
world would answer that, and both are more than this is.

**Everything else the field places.** Only `trees` and `cover` ask. What the
village, the bridge and the garden put down is placed rather than scattered,
and each of those knows where it is.
