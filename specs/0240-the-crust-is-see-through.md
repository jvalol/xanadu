# 0240 — The crust is see-through

**Status:** implemented
**Date:** 2026-12-10

## Goal

Give the crust of foam a soft edge again, by taking it out of the engine's
cutout path rather than by painting round it.

## Why there is anything to fix

Spec 0239 found the cause of the black speckle along every drift. `skin_tint`
was opaque, so the crust took the cutout path in `mesh.wgsl`, where a fragment
over `CUTOUT` writes depth like a solid one, hides the water behind it, and
then puts back only its own share of the colour. Anything a band caught part
way drew as black.

What that spec did about it was move the paint clear of all four cuts, which
works and costs the crust its soft edge: the melt went from 0.26 to a step of
0.01, so the shoreline came out as hard chips of foam rather than bubbles on
the way out. Jake's own clips are the other thing.

Taking the draw out of the cutout path had been tried before, twice, and both
times the crust disappeared from the tub. The reason is not blending. Batches
are drawn in mesh order, the tub's water mesh is made after the crust's in the
same function, and nothing else orders two see-through meshes, so the water
was simply drawn second and painted over the foam. blitzkit's spec 0146 is
that, answered.

## Behavior

`SKIN_SOLID` is 0.99, which is the one hundredth that moves the draw into the
see-through pass and nothing more: at a hundredth, the water under a whole
texel of crust is worth a tenth of a level of eight-bit colour.

`SKIN_OVER` and `LUMP_OVER` say the baths' order: the water stays at nought,
the crust is over it, the bubbles are over the crust. Said where the meshes
are made, since it is a fact about the baths and not about one frame of them.

With the crust blended, `face_clear` and its windows are gone and `FOAM_MELT`
is 0.26 again, which is spec 0227 as written. The bands are back at their own
thresholds with it.

A bubble is a dome, per `lump_mesh`. It is pushed sunk to its middle in the
crust, and until now the crust's own depth cut the ball there: what was under
the surface failed the test and was never drawn. A see-through crust writes no
depth, so the sunk half came back and read as a pale streak hanging below
every bubble. Cutting it in the mesh is the same picture and needs no depth.

`LUMP_THROUGH` goes with it, from 0.46 to 0.71. A ball went down twice, its
far half in the far pass and its near half in the near one; a dome standing in
a crust that is drawn between those two passes goes down once. Two coats of
0.46 is one of 0.708, and a pile of n bubbles comes to the same number either
way, `1 - 0.54 ^ 2n` being `1 - 0.292 ^ n`.

## What it measures

At Jake's pose, over the near crust: very dark pixels go from 0.030% to
0.004%, against 0.42% for the same frame with no crust in it at all. Pale
pixels hold at 15.6% against 17.2%. The shoreline's chips are rounded blobs
with soft edges instead of rectangles.

## Acceptance criteria

- the crust is drawn see-through — `spa::shaped::the_crust_is_drawn_see_through`
- the thinnest band leaves caps standing in a sheen — `spa::shaped::the_shoreline_is_caps_in_a_sheen`
- the water comes up through the foam that is thin — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- the crust melts into the water rather than stopping — `spa::tests::the_crust_melts_into_the_water_rather_than_stopping`
- and the engine draws each bubble see-through — `spa::tests::a_bubble_is_drawn_see_through`

## Out of scope

- Depth from the crust. It writes none now, so a bubble behind a ridge of
  crust is no longer hidden by that ridge. The sunk half is the one case of
  this that showed, and the dome answers it.
- The bubbles' own order against each other, which was already arbitrary:
  they have been see-through since spec 0232 and nothing sorted them then
  either.
- Spec 0239's `face_clear`, which is deleted rather than kept behind a
  switch. The paint it was dodging is the paint the melt wants.
