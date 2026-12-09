# 0208 Not gravel, and not slower

**Status:** implemented
**Date:** 2026-12-08

## Goal

The foam is foam rather than a heap of grit, and it costs almost nothing.

## Why there is anything to fix

Jake, 2026-12-08, of a clip he made: *the motion of the clumps looks ok, the
texture does not. the texture reads a little gravelly. and the framerate is
noticeably slower.*

### Gravel, from three places at once

**The ground between the bubbles was a fresh hash at every texel.** A texel
is two millimetres of tub. White noise at that size is sandpaper close up
and a shimmer further off, because nothing that changes every texel survives
being made smaller.

**The smallest painted bubble was eight texels, under two centimetres**, and
drawn by writing its shade straight over whatever was under it. A disc that
small with an edge that hard is a chip of gravel, and the face had thousands.

**And the relief itself was finer than the grid it is cut on.** This is the
one that did the most and is the one a picture shows: the ridge term's second
octave had features 17 cm wide on a grid of 13 cm cells. No cell could hold
its shape, so each took whatever the pattern happened to be worth there. A
spike, next to another spike. Against a dark wall that is a sawtooth
silhouette, which is exactly what a gravel pile looks like.

### Slower, from one place, and not the one it looked like

Measured rather than assumed, at one pose, with the crust drawn and not
drawn, interleaved: 22.06 and 22.51 ms between frames against 17.98 and
18.00. The crust cost **4.3 ms**.

Almost none of it was where it looked. Work went up 0.4 ms and gpu 0.5 ms, so
3.4 ms was unaccounted for. The engine's `update_mesh` writes a mesh over its
own range only while the new one is no bigger than the last; the crust is
clipped, so its size changes with every cut. Eighteen times a second, about
half of them larger than the cut before, it was taking a fresh range and
abandoning its old one.

## Behavior

**The crust pads out to a high water mark.** `spa::pad_crust` fills the spare
corners with the last one over again and the spare triangles with one corner
named three times, which has no area and draws nothing. The mark grows with a
tenth in hand, so it settles within the first few seconds and the crust is
written in place from then on. Measured after: **18.09 ms with the crust
against 17.88 without**, so 0.2 ms rather than 4.3.

**The grid's own corners are shared.** Every triangle used to carry three new
ones, so 140 cells sent 98,000 corners where the grid has 20,000. Now 27,866,
and 1.26 MB a send rather than 3.5. Worth doing and not the fault: on its own
it bought 0.75 ms of the 4.3.

**The crust's shape is coarser than its grid.** `FOAM_RIDGE_GRAIN` is 1.05
rather than 2.6 and the second octave is 1.7 times it rather than 2.3, so the
finest thing the relief asks for is about 50 cm against cells of 13.

**The painted ground is mottled rather than hashed.** `spa::face_mottle`
reads the noise off a lattice and eases between, over 16 texels and 8. The
smallest bubbles are gone, leaving 7 cm and 4 cm, which is the size of a
clump rather than of a bubble, and each blends in over the last seventh of
its radius instead of being stamped on.

*Superseded the same day.* Specs 0209 and 0210 took the scattered bubbles
and the ground between them out altogether, and `face_mottle` went with
them: there is no ground left to mottle. What holds from this spec is the
relief being coarser than the grid, and the padding.

## Acceptance criteria

- The crust's shape is coarser than the grid it is cut on, where what Jake saw is not — `spa::tests::the_crusts_shape_is_coarser_than_its_grid`
- A padded crust is one size, where an unpadded one is not — `spa::tests::a_padded_crust_is_one_size_and_draws_the_same_thing`
- Its spare triangles all draw nothing and name corners that exist — the same test

## Out of scope

**The engine giving a varying mesh a stable range of its own.** Padding at
the call site is the narrow fix. `update_mesh` deciding by a capacity rather
than by the last size would fix this for everyone, and that is a change to
blitzkit with its own spec.

**Whether the texture is right.** Six per cent of cells still climb steeply,
and those are the shoreline, where foam meets water and is meant to have an
edge. Whether what is left reads as foam is Jake's call and not a number.
