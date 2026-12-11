# 0226 — Foam is a mass, not a tiling

**Status:** implemented
**Date:** 2026-12-09

## Goal

Make the crust read as a heap of bubbles with air in it rather than as a
picture of bubbles laid on the water.

## Why there is anything to fix

Jake, 2026-12-09: *reads like texture on a fluid surface, not volumes of air
created by the turbulence of jets in water creating bubbles.*

He is describing what it was. Dumped to a file and magnified, the painted
face was a Voronoi: every texel belongs to the nearest middle, so the
bubbles tiled the plane as pale polygons with a hairline between them and no
gap anywhere. Its whole range ran from about 0.8 to 1.0. A photograph of
foam is white and is full of shadow, and this had no dark in it at all.

Two things were tried first and were wrong.

**Depth in the picture**, which is the engine's spec 0144. It cannot help
here: the crust's bubbles are painted already lit, so parallax drags a
painted highlight along the surface and the bubble reads as a plate with a
hard rim. Recorded there.

**More height in the crust.** Not available. The tub's freeboard is
`TUB_FREEBOARD` and `the_crust_never_stands_higher_than_the_rim_it_sits_in`
holds the crust under it, because foam taller than the rim hid the far rim,
the far wall and the water. At 0.22 of thickness the crust piles 0.212 m
against a rim of 0.120, so there is about a quarter more to be had.

## Behavior

**A bubble is a round cap, bubbles overlap, and where no cap reaches you are
looking into the mass.** The topmost cap over a texel is the one whose
shoulder stands highest there, which is what puts one bubble in front of
another.

**Three layers, each half the size of the one above and dimmer.** Where the
top layer's cap has run out the next is read instead, and under that a
third. That darkening downwards is the whole of what says the stuff has a
depth to it: what is between two bubbles in foam is more bubbles, not water.

**A bubble is a shell and not a pebble.** Through the middle you see what is
under it; near the rim the film is edge-on, the way through it is long, and
it goes bright. A solid hemisphere lit from above is a wet stone, which is
what this drew before.

**Brightness and solidity are two answers now, not one.** The face carried
its own cut in its alpha, read off the brightness, which held while the only
darks were hairlines. It stops holding the moment the paint has a dark in it
on purpose: the shadow down a gap between two bubbles is where the foam is
deepest, and reading it as thin punches the crust full of holes exactly
where it is thickest. Spec 0217's lace is kept, off the taper at each cap's
own rim.

**And more of a bubble's shade is the light than used to be.** The darks are
the same whichever way the sun is, so they dilute the one signal that says
the bubbles are lit at all.

## Acceptance criteria

- the water still comes up through the foam that is thin — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- every bubble is still lit as its own sphere — `spa::tests::every_bubble_on_the_face_is_lit_as_its_own_sphere`
- the painted bubbles still swell and go — `spa::tests::the_painted_bubbles_swell_and_go`
- the foam still heaps where the air comes up — `spa::tests::the_foam_heaps_where_the_air_comes_up`

## Out of scope

- The silhouette of the crust against the room, which is the height field's
  and is capped by the rim as above.
- Bubbles as real geometry standing on the crust. Built and measured on
  2026-12-09: it draws cheaply off the crust's own grid, and at the size the
  paint uses it is invisible from where Jake stands. Spec 0213 took the last
  lot off for reading as marbles, and nothing about this would have fixed
  that.
