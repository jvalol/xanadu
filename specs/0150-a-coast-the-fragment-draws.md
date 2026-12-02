# 0150 A coast the fragment draws

**Status:** implemented
**Date:** 2026-12-02

## Goal

From a height the coastline is a curve, not a staircase of triangles.

## Why there is anything to fix

Spec 0141 cuts the ground into one mesh a kind, so a triangle is the smallest
piece of world there can be and the edge of the sea is a staircase of them.
Spec 0146 raised the ball to 480 by 240 and said that put a cell under two
pixels from the moon's own ring, which is true of that world and of no other.

On a world 213 kilometres round a cell is 2794 metres. Seen from 27 kilometres
up, each step of that staircase projects edge-on to a long thin sliver and the
coast wears a comb of them. Jake, from there: *looks weird.*

**Four things it is not**, each measured rather than reasoned:

- Not the picture. A flat white texture gives a pixel-identical comb.
- Not the data. Every bucket's longest triangle edge is 3951 metres, exactly
  the diagonal of the ball's own 2794 metre cell.
- Not the draw order or two meshes being coplanar. Twenty metres of separation
  per kind changes nothing.
- Not the pole's own fan, which was the first theory: a coast far from the pole
  combs just as hard.

It is the coastline itself, at the one angle that magnifies it. And no
triangle count reaches a curve: going from 92 pixels a step to five wants
eighteen times the segments, which is three hundred times the triangles.

Jake: *per fragment cut sounds right. i want the planet to look realistic from
great heights.*

## Behavior

**The engine already does this.** Spec 0119's `Cut` thresholds a texture's
alpha per fragment, and `MeshData::sphere` already lays longitude against
latitude down as its own map. A sphere wearing a height field, cut at the
waterline, has a coast the fragment decides. Nothing in the engine changed.

**`world::far_ball` is the same ball with the map it was born with.**
`ground_mesh` spends that map counting grass tiles over it, which is right for
four metres of picture laid thousands of times and useless from a height.

**`world::maps_at` says which way a texel looks**, and lives beside the mesh
rather than beside the map. `MeshData::sphere` lays longitude down as `1 - u`
so a picture reads the right way round from outside; a map built from `u`
straight is every continent flipped east for west, and nothing about the
picture says so. It is a plausible planet with the wrong one on it.

**`land::face` is the world as one picture**: rgb the colour of the land there,
alpha the height field. The colour is read between texels and should be, since
a desert running into a steppe has no line in it. The coast has a line, and
that comes out of the alpha through the cut.

**Every level drawn from the field**, for the reason spec 0138 gives about the
sky: a mip of a cut-out is an average of a field, an average of a height field
sits near the waterline, and a coast three levels down dissolves into a band of
half-land.

**The sea is the ball and the land is cut over it**, a hair further out so that
depth decides which is in front rather than whichever run the engine batched
first.

**`MAPS_FROM` is a plain height and not a share of the radius**, which is the
opposite of what spec 0148 did and took a frame to learn. The first build made
it ten metres of the arcade's own world, on the argument that the comb's
visibility goes by the radius at both ends. That is true of the comb and
useless here, because the other half of the question is whether the grain is
still worth drawing, and that is a four metre picture at an absolute distance.
Ten metres up over the garden the map drew flat green where there had been
grass.

Twelve hundred metres: on the arcade's own world that is nearly four radii out
and in orbit, where the grain has been under a pixel for a long while. It does
change that world's view from orbit, and for the better, which is what was
asked for.

Measured at Jake's pose and radius: the GPU goes from 2.07 ms to 2.26 and the
frame's work from 9.12 ms to 5.63.

## Acceptance criteria

- A map on the far ball reads the way the ball is
  wound. — `world::tests::a_map_on_the_far_ball_reads_the_way_the_ball_is_wound`
- And the far ball is the ball, at the world's own size, keeping the map
  `ground_mesh` spends. — `world::tests::the_far_ball_is_the_ball`

### Verified by hand

- **`--radius 213451` from 27 kilometres up**, where the comb was and where the
  coast is now a curve with a shore along it.
- **The arcade's own world from 120 metres**, which is below `MAPS_FROM` and is
  the same draw it always was.

## Out of scope

**The texel's own grid.** 2048 across is 654 metres a texel on that world, and
a height field read between texels and thresholded gives a contour rather than
a staircase, so the edge lands sub-texel. Close enough in and the
interpolation's own diamonds show. The cure is a bigger map or the field
evaluated in the shader, and the second one would put xanadu's terrain inside a
sixteen-game engine.

**Relief, still.** The map says what is at a place, not how high it stands.

**Anything but the ground.** The trees, the buildings and the field's own cover
are drawn as they were, which above `MAPS_FROM` is nothing at all: spec 0146
stops the field at five hundred metres.
