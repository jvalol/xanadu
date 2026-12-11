# 0230 — The tile must not read as wallpaper

**Status:** implemented
**Date:** 2026-12-09

## Goal

Stop the foam reading as a repeating pattern.

## Why there is anything to fix

Jake, 2026-12-09, standing over the tub and looking down it: *the bubbles/foam
look like repeated patterns, like a carpet or wallpaper.*

## Why the face cannot answer it

A tile of 28 cm goes into an 18 m tub sixty four times, and from up there you
see all of them at once. However chaotic one tile is, sixty four of it in rows
is a pattern, and spec 0229 had just spent its whole effort on making the one
tile chaotic. That was the wrong lever twice over: the first round of it chased
a halftone that came from the tile being too small, and this is the same tile
being seen too many times.

Nothing about the picture fixes a picture repeating. What fixes it is that the
repeat does not land in the same place twice.

## Behavior

Each corner's uv is pushed about by a slow field a few metres across,
`FOAM_SWIRL` turning over a third of a time a metre and `FOAM_SWIM` sliding the
face by up to 1.6 tiles. Two places a few metres apart are reading opposite
ends of the tile, and because the field has a slope between them, the spacing
changes as well as the offset, so the tile is not merely shifted but stretched
by a little, differently everywhere.

It is anchored to the room and not to the drift, so the foam swims through a
distortion that stays put, which is what moving water does to what floats on
it.

**Wide enough to break the repeat and gentle enough to walk over.** The two
halves pull against each other: a warp steep enough to stretch a bubble inside
its own cap is a smear. Between two corners of the crust's grid, 12.9 cm apart,
this one changes the face's own step by under a third. At `FOAM_SWIM` of 9 it
is 105%, which turns the face over on itself.

## Acceptance criteria

- the face does not land in the same place twice — `spa::tests::the_face_does_not_land_in_the_same_place_twice`
- a painted bubble is still the size a bubble is — `spa::tests::a_painted_bubble_is_the_size_a_bubble_is`
- the painted grain is still bright, and is still grain — `spa::tests::the_painted_grain_is_bright_and_is_grain`

## Out of scope

- A bigger face. Painting one costs 3.5 ms at 256 texels, every `FOAM_RATE`,
  and four times that is a hitch. A face large enough to not repeat across a
  tub at a bubble's size is not reachable this way.
