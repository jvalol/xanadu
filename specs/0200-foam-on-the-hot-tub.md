# 0200 Foam on the hot tub

**Status:** implemented
**Date:** 2026-12-08

## Goal

The hot tub is bigger, it is blown from four jets instead of one, and what
stands on it is a field of white foam rather than a rippled blue plane.

## Why there is anything to fix

Jake, with a photograph, on 2026-12-05: *this can wait but the hot tub could
be bigger and have texture and foam like this.* What his picture has is a
field of white foam with standing peaks where the jets come up, broken caps,
and a drift of bubbles over the flatter parts. What the arcade had was a
heightfield 2.2 metres across with one disc pushing its middle.

## Behavior

**The tub grew out of the dead strip behind it and not out of the walkway.**
The wall face is at x -17.15 and the pool's water at -21.65, 4.5 metres
between them. The old tub left 0.67 metres of nothing behind it and 1.17
metres of walkway in front, and a body is 0.9 across and wants 1.05 clear, so
the walkway could not give anything up. `TUB` is 3.0 where it was 2.2 and
`TUB_AT` moved from 2.0 to 1.7, which spends the dead strip, buries the cap
three centimetres into the end wall and leaves 1.07 of walkway. `TUB_CELLS`
goes 24 to 32 so a cell stays near 12 centimetres.

**Four jets, on the diagonals.** One push in the middle rose and fell as a
whole, which is a bellows rather than a boil, and a peak is a place the water
is pushed that the water beside it is not. `spa::jets` puts four on a ring at
`JETS_OUT`, each pushed at `TUB * 0.16` where the one was pushed at
`TUB * 0.35`. The half turn in `jets` puts them out towards the corners, so
no jet lines up with a side of a square tub.

**The foam is a pile of balls.** Three drafts were flattened balls, more and
smaller each time, 54 of 0.20 then 220 of 0.105 then 420, and every one read
as a raft of discs. The fourth was a lobed cutout picture on flat quads, and
it worked at five metres and fell apart at one: Jake, walking up to it, *the
foam looks terrible*, and he is right. Up close each clump is a scalloped
flower with a dark seam round it, the field is a mosaic of separate pieces,
and lying in one plane it has no body at all.

So it is a ball again, and what was wrong with the first three was never the
ball. They were a tenth as tall as they were wide, so each was a disc; drawn
at a tenth of their alpha, so the water came through and the field was a
haze; lit by lamps that are all under the water, so they came out grey;
pushed before the surface, so a sheet four tenths see through lay over them;
and floating 1.4 centimetres up, which is under the crests of a tub being
blown. Those are five separate faults that each produce the same complaint,
and fixing them one at a time is why this took as long as it did.

`BUBBLES` is 3,600 on `foam_ball`, a sphere of eleven by seven, because the
engine's own eighteen by twelve is right for a thing you look at and wasteful
for one that is a few pixels across. On the offscreen render, timed three
times interleaved, they cost 0.25 seconds on a run of 10.9. That is not a
live frame rate and nobody has measured one.

**Mostly small ones.** Spread evenly over the range, every bubble is near
enough the same size and the pile reads as marshmallows. The share is squared,
so it is a few big ones with the gaps packed out by little ones.

**The pile is the point.** `HEAP_HIGH` and `HEAP_WIDE` stand the foam up over
a jet and let it lie flat away from one, which is the thing the quads could
not do at all. `FOAM_UP` floats the whole field over the crests and `SUNK`
sets how deep a bubble rides in its neighbours, which is what makes a field of
balls a mass rather than a bag of marbles.

**It is lit rather than being lit, but only partly.** Every lamp in the tub is
under the water, so a bubble left to the room comes out a dim teal and
brightening its colour as far as a multiplier of six does nothing. All of it
the other way is flat white, and a pile of flat white balls is one white blob
with no pile in it. `FOAM_GLOW` is 0.62 of the way, which leaves enough of the
room's own light on them to tell one from the next, and `FOAM_VARIES` gives
each its own white besides.

**Drawn after the water.** The tub's surface draws at four tenths see through,
so a bubble laid under it wore that blue however white it was painted.

**It goes by shrinking rather than by fading.** A white thing at a third of
its alpha over dark water is a smooth grey disc, and a third of the field
reading as grey plates is a fault two drafts had.

**The steam leaves from over the foam.** `PUFF_FROM` is 0.16, where a puff was
born at the water line: a grey ball among white foam reads as soot rather than
as steam. Giving the tub's steam light of its own was tried and is worse, the
puffs then reading as hard grey coins hanging in the air, so the steam is the
pale grey it always was and only starts higher.

`the_baths_are_drawn` reblessed, 3.3 per cent of its pixels, all of them the
tub's rim and the steam over it.

## Acceptance criteria

- The foam is never drowned by what the tub's surface actually does — `spa::tests::the_crust_rides_on_the_water`, which replaced this spec's `the_foam_floats_over_the_chop` when spec 0205 took the fixed height away: the crust reads the water under each of its own corners, so there is no height left for a crest to beat.
- No bubble hangs over the side, at any moment of the churn. — `spa::tests::no_foam_hangs_over_the_tub`
- The foam stands in a pile over a jet and lies flat away from one. — `spa::tests::the_foam_heaps_where_the_air_comes_up`

## Out of scope

Whether the field reads as jet foam or as bubble bath, which is Jake's to say
and was never going to be settled by a test.

The live frame cost of 3,600 spheres. What is measured here is an offscreen
render, which is one frame drawn once and says nothing about what the window
does under a camera that moves.

Three tests were written during this that passed their own negative control,
each the same shape: the test worked its bar out from the constant it was
there to check, so breaking the constant moved the bar with it. Two measured
the picture instead and the third was given a number of its own. The shape is
worth watching for rather than the three instances.
