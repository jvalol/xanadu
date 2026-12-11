# 0227 — The crust melts into the water

**Status:** implemented
**Date:** 2026-12-09

## Goal

Stop the foam ending on a line.

## Why there is anything to fix

Jake, 2026-12-09: *the bubbles have a hard edge against the water. it's
abrupt. it should be subtle, faded, naturally, almost fractally.*

And on the first answer to it, which scattered loose bubbles off the edge:
*now there's just balls floating on the water. the bubbles should melt into the
water, they are a part of and made from it. there should be froth, not balls.*

## Why the outline itself cannot answer it

The crust is cut where `foam_at` crosses `FOAM_EDGE`, walked between the
corners of a grid whose cells are 12.9 cm. The field's finest octave is 4.3 a
metre, a wavelength of 23 cm against that grid's Nyquist of 26. There is no
finer line to be had there: a finer octave aliases rather than draws, and a
finer grid is what spec 0205 measured at fifteen frames a second against fifty
four.

What is wanted instead is the paint eaten away a little more the thinner the
foam is. No fragment can be told how thick the foam under it is:
`blitzkit::mesh::Vertex` carries a place, a normal and a uv, and there is no
fourth thing to put it in.

## Behavior

The sheet is drawn in four bands by thickness, each its own mesh and its own
draw, each cut harder than the one inside it, and which draw a triangle went in
is the only thing that knows how thin it is. The engine's `push_glowing_cut`,
written for this in the engine's spec 0145, carries the glow and the cut
together, which no push did before.

Within a band the dissolve is at the texel, which is 2.6 cm, so what the eye is
given is a fine lace thickening inwards rather than a line. The cut's width is
`FOAM_MELT`, wide enough to eat the rim of a painted bubble before its middle,
which is what makes one look like it is going rather than gone.

**The bands are set off the crust's own spread and not off its deepest point.**
This is the fault that made the first build of this useless. Measured over a
tub: half the wet grid is under 1.06 cm thick and the deepest drift is 8.4. The
sheet is thin nearly everywhere, because its depth goes as the cube of a ridge
pattern, so bands cut off the deepest point put nearly all of it in the band
that is eaten hardest and dissolved the whole thing.

**And the crust covers less of the water than it did, to leave the melt
somewhere to happen.** Jake, 2026-12-09: *the melt is barely noticeable, and
maybe the percentage of the water covered with bubbles is too much to give room
for the melt to be realistic.* He was right about the cause. At `FOAM_FROM` of
0.36 the crust covered 62% of the tub, and what that leaves between one drift
and the next is a channel rather than open water: a melt a hand's width across
has nothing to melt into and reads as a slightly ragged join. At 0.42 it covers
47%, the drifts still run into one another, and every edge has clear water
beside it to come apart over.

The bands are cut harder for the same reason, 0.30, 0.56 and 0.80 against the
first build's 0.18, 0.38 and 0.60, and they are set at the thinnest 15, 35 and
55 hundredths of the sheet rather than its thinnest fifth.

Each triangle goes in exactly one band, chosen by its own corners, so the bands
tile the sheet rather than lying over one another. A triangle with dry corners
reads thin and lands in the outermost band, which is where the shoreline wants
it.

## Acceptance criteria

- the crust melts into the water rather than stopping — `spa::tests::the_crust_melts_into_the_water_rather_than_stopping`
- a padded band is still one size and still draws the same thing — `spa::tests::a_padded_crust_is_one_size_and_draws_the_same_thing`
- the water still comes up through the foam that is thin — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- the crust still never stands higher than the rim it sits in — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`

## Out of scope

- **Loose bubbles off the edge.** Built first and taken out again. A bubble at
  the size the paint draws is a smooth ball of a dozen pixels, which reads as
  an object sitting on the water rather than as foam coming apart, and a sheet
  that ends in a scatter of those has swapped a hard edge for a field of
  beads.
