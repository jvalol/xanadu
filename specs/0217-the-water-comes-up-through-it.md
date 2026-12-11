# 0217 — The water comes up through it

**Status:** implemented
**Date:** 2026-12-09

## Goal

Cut the crust with the film it paints, so foam and water interleave
instead of meeting on a line.

## Why there is anything to fix

Jake, 2026-12-09, with a photograph of his own tub: *still a long way off
from realistic.*

Two pictures, measured rather than looked at. The foam's colour is
already right: the arcade reads (124, 131, 144) against the photograph's
(125, 129, 132). The water is not, at (114, 124, 139) against (38, 65,
63), so it is three times too pale and blue where the photograph's is
nearly black-teal.

But darkening the water alone brings back the pack ice of spec 0205,
because the arcade's open water sits in large clean expanses and the
photograph's barely exists. What looks like water there is tendrils and
seams threaded through foam, one to five centimetres across, and the foam
ends in a fringe rather than on a contour.

## Behavior

**The lace is cut in the face, because nothing else is fine enough.** The
crust is a grid of `FOAM_CELLS` over eighteen metres, so a cell is 12 cm
and the finest thing its outline can hold is two of them. The painted
face is 1.6 mm a texel. So the film's own value goes into the face's
alpha, raised by `FACE_THROUGH`, and the engine cuts every texel under
`blitzkit::text::CUTOUT`. That is spec 0119 of the engine and it was
already there, so nothing in blitzkit changed.

Raised rather than taken straight, because the value is a brightness and
this is a thickness: the power is how far down the film has to be before
the water comes through it.

**And not as translucency**, which is what was tried first. An alpha below
one on the colour moves the whole draw into the pass that blends, where
the crust loses to the water under it and goes from the tub altogether.
0.80 and 0.97 came out pixel for pixel the same, so it was never a number
to tune. Two builds said that and no amount of reading the shader would
have.

## Acceptance criteria

- the engine reads the crust's face as holed, so it is drawn in the pass that keeps the holes — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- and between a seventh and two thirds of the face is cut away, since nothing cut is the hard shoreline this replaces and everything cut is no foam at all — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`

## Out of scope

- The water's own colour, which is the other half of the measurement and
  is left alone deliberately: with a lacy edge it may now take the
  darkening that would have made ice before, and that is the next change
  rather than this one.
- The scale of the lace, which is the painted tile's and repeats every
  42 cm. The photograph's structure runs to half a metre and the tile
  cannot hold it.
