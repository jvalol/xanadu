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

**The foam is a picture on flat quads, not geometry.** Three drafts were
flattened balls, more and smaller each time: 54 of 0.20, then 220 of 0.105,
then 420. Every one read as a raft of discs, because a ball's silhouette is a
clean ellipse from anywhere you stand and foam has no clean edge at any size.
`foam_picture` draws a clump of `BUBBLES` bubbles whose alpha is the shape of
it and whose colour carries the films, and `foam_mesh` is one quad lying in
the water's plane.

**The clump's outline is lobed and that is what fixed it.** Raising the count
never did: a picture with a round outline made round clumps at every count
tried, and at 130 densely packed bubbles the outline was a doily. `CLUMP_LOBE`
wobbles the boundary three ways round, `LOBE_WEIGHTS` says how they weigh, and
each quad is turned its own way, so one picture drawn 230 times is not one
thing drawn 230 times.

**The rings are in the colour and the clump is in the alpha.** Drawing each
bubble as a ring in the alpha too left the gaps between bubbles as holes with
teal water behind them, and a clump of those reads as lichen on a rock. Foam
is packed: the films are what you see and there is nothing to see between
them, so the alpha closes the clump up and `BUBBLE_RIM` only shades it.

**It is lit rather than being lit.** Every lamp in the tub is under the water,
so a quad lying face up takes nothing off any of them and comes out whatever
the room's ambience is, which here is teal. Four rounds of brightening
`aim::FOAM` did nothing for that reason, up to a multiplier of 6.0 that was
still teal. `FOAM_GLOW` is how this building already says white, the pool's
rays doing it a metre away.

**Drawn after the water and over the crests.** The tub's surface draws at four
tenths see through, so a clump laid under it wore that blue however white it
was painted. And a clump floats at `CLUMP_UP`, which was 1.4 centimetres
first: the surface of a blown tub stands well over that off still, and every
crest that rose through the foam's plane was drawn over the clump above it,
coming out as smooth grey bowls lying in the white. Four theories went by
before anybody asked the water what it does.

**It goes by shrinking rather than by fading.** A white clump at a third of
its alpha over dark water is a smooth grey disc, and two drafts had a third of
the field reading as grey plates among the white. A clump shrinks and stays
solid instead, and the alpha only takes off the last breath of it.

**Thinner the further from a jet.** Every clump the same makes a lid: the tub
paved white from rim to rim, which is ice and not foam. Which clumps are there
thins with the distance from the nearest jet, and the ones that are there stay
solid, so the rim is open water with a drift over it.

**`CLUMP_HOLD` is the number and the reach is worked out from it.** It was
written as reach plus fat first, which forgets that the lobes push a bubble
out past the reach: the picture painted to 0.473 where the hold said 0.440, so
the far side of a lobe went over the tub's edge and the outermost bubbles went
over the quad's own edge and were cropped. `BUBBLE_REACH` is now
`(CLUMP_HOLD - BUBBLE_FAT) / LOBE_MOST`.

That shrank the painted clump by a quarter inside a quad that knew nothing
about it, and the field came apart into separate white blobs with water
between them, from a change meant only to stop a lobe hanging over the edge.
`CLUMP` is 0.45 where it was 0.34, which puts the foam back at the width it
was drawn at.

**The steam leaves from over the foam.** `PUFF_FROM` is 0.16, where a puff was
born at the water line: a grey ball among white foam reads as soot rather than
as steam. Giving the tub's steam light of its own was tried and is worse, the
puffs then reading as hard grey coins hanging in the air, so the steam is the
pale grey it always was and only starts higher.

`the_baths_are_drawn` reblessed, 3.3 per cent of its pixels, all of them the
tub's rim and the steam over it.

## Acceptance criteria

- The foam floats over what the tub's surface actually reaches, asked of the water rather than guessed. — `spa::tests::the_foam_floats_over_the_chop`
- No clump's bubbles hang over the side, at any moment of the churn. — `spa::tests::no_foam_hangs_over_the_tub`
- The picture stops where `CLUMP_HOLD` says it does, measured off the picture and not off the constant. — `spa::tests::the_foam_picture_stops_where_it_says_it_does`
- The picture's border is clear at every level a clump is drawn at, so its far edge does not wear its near one. — `spa::tests::the_foam_picture_keeps_off_its_own_edges`

## Out of scope

The standing peaks, which `CLUMP_HEAP` makes bigger and denser over a jet and
which do not read as peaks from a standing eye: foam has no height here, every
clump lying in one plane, and a heap is a wider patch rather than a pile.

Whether the field reads as jet foam or as bubble bath, which is Jake's to say
and was never going to be settled by a test.

`keeps_off_its_edges`, written to clear the picture's border at every mip the
way the garden clears its sprigs', and taken out again once the reach was
worked out backwards from the hold: the margin is 0.144 of the picture where
it was 0.027, which keeps the border empty on its own, and the test is what
catches it if that stops being true.
