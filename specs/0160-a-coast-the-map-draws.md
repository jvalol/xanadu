# 0160 A coast the map draws

**Status:** implemented
**Date:** 2026-12-03

## Goal

The coastline you see standing on the world is the one the map has, not the
edge of the triangle the ground is made of.

## Why there is anything to fix

Spec 0141 cuts the ball into one mesh a kind, deciding what a triangle is
once, at its middle. The ball is 480 by 240 quads whatever size the world is,
so on `--radius 213451`, a world 1,341 kilometres round, a quad is 2.8
kilometres of coast in one step. From a
few hundred metres up that reads as a comb: wedges of sea-coloured ground
running into the land, flat and all the same colour. Jake, with a clip of it:
*there are those stripes again.*

Spec 0150 already answers it from far away. Out past [`land::MAPS_FROM`] the
ground is the world map laid over the ball and cut by spec 0119's threshold,
which is a decision a fragment makes rather than a mesh, so there is no
staircase in it at any size. What was missing was the same thing in under
that height, where the ground wears its grain and a map of colours will not
do.

The engine had no way to say it. A cut was the surface's own alpha, so a
surface cut one way and coloured another was two pictures of the same thing,
and a tiling grain cannot carry a coastline at all: a grain repeats and a
coast does not. blitzkit's spec 0132 is the half of this that went in the
engine.

## Behavior

**The sea is the whole ball and every land is cut over it.**
`land::ground_meshes` hands back `Kind::Ocean` as the entire ground mesh, and
the land kinds as the triangles with any land in them. The sea is drawn
plain, the lands with `push_cut_wrapped` over `land::face`'s alpha at
`land::coast`'s threshold, which is the same picture and the same threshold
the draw out past [`land::MAPS_FROM`] uses. So the coastline is the same line
at both heights and crossing between them moves it nowhere, which is checked
by eye: the same frame shot through each draw puts every shore in the same
pixels.

**A triangle is drawn by the land at its middle, or by the first of its
corners that is dry.** The middle is spec 0141's rule and every triangle away
from a coast still takes it. The corners are what adds the triangles the
coast runs through, which have land in them and a water middle, and without
which the cut would have nothing to work on and the comb would come back
inverted.

**All of the ball for the sea, and not the triangles with water in them.**
A lake smaller than a triangle is a lake all four samples can miss, and a hole
the cut opens with no sea behind it is a hole through the world. 230,400
triangles drawn once, against a frame that already makes 1,300 draws.

**`land::apart` is how far two balls of one world stand.** The engine batches
by key rather than by the order things were pushed, so two draws at identical
depth are decided by whichever run came out of the map last. Two centimetres
of the arcade's own world, scaled to whatever world this is. One number
because it is one question, asked by both draws that put a land over a sea;
they move different balls, the map's land out and the grain's sea in, because
the near ground is the thing you are standing on and must not move.

**With no map there is no cut.** The ground is drawn the way spec 0141 drew
it, comb and all, which is better than no ground.

## Acceptance criteria

- A triangle with land at a corner and water at its middle is drawn by that land. — `land::coast::a_triangle_the_coast_runs_through_is_drawn_by_its_land`
- A triangle that is sea through and through is drawn by no land. — `land::coast::a_triangle_the_coast_runs_through_is_drawn_by_its_land`
- Away from a coast the kind is still the one at the middle. — `land::coast::a_triangle_that_is_all_land_is_drawn_by_what_its_middle_says`
- The sea is every triangle of the ball. — `land::coast::the_sea_is_the_whole_ball`

### Verified by hand

- The comb is gone and the coast is where it was: `./stand 679.49 853.16
  -247.82 854 247.8 -35 750 --day 1000 --picture-to <file> --picture-for 2`,
  shot before and after. Before, every shore is a staircase of right angles
  with a serrated sand edge; after, the same shores are smooth curves in the
  same places.
- And the handover moves nothing: the same frame with `MAPS_FROM` staged down
  to 1.0 draws the map's own coast in the same pixels.

## Out of scope

**Where one land meets another.** Desert into steppe, shore into grass: those
are still a triangle's edge, and the serration left along a sand strip is
that and not a coast. There is no line in the world where they meet, so a
mask would have to be a second picture per kind to say where one is.

**A patch of land smaller than a triangle.** Four samples can miss it, so it
is drawn from out past [`land::MAPS_FROM`] where the map is the whole of the
ground, and not from close up.

**The walked ground.** Nothing here moves a triangle, so where you can stand
is unchanged: a shore you walk to still ends where spec 0141 put it, and the
cut is what you see rather than what holds you up.
