# 0161 A coast between the texels

**Status:** implemented
**Date:** 2026-12-03

## Goal

The world map's alpha holds how far a place is from the nearest coast rather
than how much of it is land, so the shoreline the cut draws is a contour of a
smooth field and lands between texels instead of on them.

## Why there is anything to fix

Spec 0160 took the coast off the mesh. What it put it onto was the map, and
the map has a grid of its own: 2048 by 1024 over a world 1,341 kilometres
round is a texel 655 metres across. Jake, flying at 28.9 km with a shore in
frame: *can't they be smoother?*

They can, and the reason they were not is what the alpha held. Coverage is
how much of a texel is land, counted over sixteen samples, and over a field
whose features are far bigger than a texel that answer is nought or one
almost everywhere: the partials are a ring one texel wide along the shore.
A threshold over data that is already binary traces the grid the data is on,
which is a staircase of right angles wherever a coast is near enough to see
one. Bilinear filtering does not save it, because what bilinear reads either
side is already saturated.

Spec 0150 chose coverage over a plain height field for a real reason: a mip
of a height field is the field point-sampled at a fraction of the world, and
a hard threshold over that is a handful of enormous angular blades. Jake,
looking at one: *this is bad.* A distance field has neither problem, which is
why it is the usual answer to exactly this.

## Behavior

**The alpha is a distance, in the drawn level's own texels.** Nought a spread
of texels out to sea, a half at the waterline, one the same distance inland.
`land::coast` still cuts at a half, and still at every level, because every
level measures in texels of its own size.

**The distance is the field over its own slope.** The nearest coast is where
`land::height` crosses `land::SEA`, and how far away that is, to first order,
is how far the field is from `SEA` divided by how fast it is changing there.
The slope is a central difference over one texel in each of two directions
along the ground. Five reads of the field a texel against the sixteen the
coverage count took.

Exact only where the field is a plane, and wrong in a flat basin a whisker
under the waterline, where the slope is nothing and the answer runs away. It
is clamped to the spread either side, which is where such a place is
saturated anyway.

**A coarse level reads a coarse slope**, the step being that level's own
texel. So a level gets the coast that level can draw rather than the top
level's coast point-sampled, which is the fault spec 0150 wrote coverage to
avoid.

**`land::SPREAD` is four texels.** The alpha has to still be changing one
texel out, which is where a bilinear read looks; at a spread of one it has
saturated by then and the grid comes back. Against that, eight bits over
twice the spread puts a step of the alpha at `spread / 128` of a texel, 20
metres at the top level's 655 for a spread of four and 102 metres for one of
twenty.

**The frozen cap is ground.** `land::at` calls anything below `land::FROZEN`
`Ice` whatever the water beneath it is doing, so a cap over open ocean is
something to stand on and something the height field calls sea. Its edge is a
line of latitude rather than a contour, so it is measured as its own distance
and the two are unioned by taking whichever is further in. Without that the
cut takes the cap out and leaves open water at the bottom of the world, which
is what the map did before this: 158 of 246 directions sampled inside the cap
are under the waterline, measured 2026-12-03.

## Acceptance criteria

- Eight texels across a coast take at least five different values, so the alpha ramps rather than steps. — `land::coast::a_coast_is_a_ramp_and_not_an_edge`
- The map says land exactly where the field does, away from the cap. — `land::coast::the_half_is_the_waterline`
- The cap reads as ground. — `land::coast::the_cap_is_ground`

### Verified by hand

- Jake's own frame: `./stand 33412.55 26234.50 -13594.56 26236.05 8167.8
  -40.6 658.2 --seed 123124 --radius 213451`, shot before and after.

## Out of scope

**Where one land meets another.** The alpha says where there is ground, not
which ground, so a desert running into a steppe is still the map's rgb read
between texels, which is right: there is no line in the world there.

**How fine the map is.** This makes the shoreline smooth at the size the map
already is; it does not make the map hold more coast. A bay narrower than a
texel is still not in the picture.

**The near ground's kind boundaries.** Spec 0160 leaves those on the mesh and
this does not move them.
