# 0205 The foam is a crust

**Status:** implemented
**Date:** 2026-12-08

## Goal

The foam on the hot tub is a continuous white crust with clear channels cut
through it, the way a blown tub actually looks, rather than a field of balls
on open water.

## Why there is anything to fix

Jake, 2026-12-08, with three photographs of a tub being blown: *this is what
hot tub bubbles and foam look like.* What they show is one surface. A white
crust covers most of the water, ridged where it has piled and thinning to a
film at its edges, with sinuous channels of clear water drawn through it and
folded over by whatever the water underneath is doing. The only bubbles you
can count are the ones lying one deep where the crust has run out.

Specs 0200 and 0204 both made the foam out of balls, and no arrangement of
balls can be that. The reason is the tub's size rather than the balls. Spec
0201 took it to eighteen metres, which is 324 square metres of water. Foam
at the size in the photographs, five to ten millimetres, needs four to
sixteen million bubbles to cover that once. The whole fifteen thousand
budget at 37 mm covers five per cent of the tub. So what a ball could be
here was a marble on open water, which is what it looked like.

## Behavior

**`spa::foam_skin` cuts the crust as one mesh standing on the water.**
Thickness comes from `spa::foam_at`, a warped value-noise field: the pattern
is read at a place the pattern itself has moved, which is what draws the
channels out into curls rather than leaving rounded islands with clean
coasts. The crust is thicker over a jet, where foam is made, and it has a
ridge term of its own at its own size, a hand across rather than a metre.

**It is clipped to its own edge and not to the grid's.** The first build
drew a cell or dropped it whole, which draws every channel bank as a
staircase of cell-sized steps: an outline you can follow, which is the fault
spec 0200 threw the cutout quads out for, arriving by another road. A
triangle with some corners dry is cut on the line where the crust ends and
the dry corners are replaced by points on that line. Nothing here carries
alpha, so the cut is at a thickness worth drawing rather than at nothing.

**It rides on the water** rather than at a height of its own, which is what
spec 0200's `FOAM_UP` was for and no longer has to be: there is no fixed
height for a crest to beat.

**The grain of it is painted on, and had to be.** `spa::foam_face` is a
tiling picture of packed bubbles at three sizes, each shaded as a little
dome with a dark rim, laid on the crust at 0.6 m a tile. A bubble there
costs a texel rather than a draw, so there are bubbles over every square
metre of the tub rather than over five per cent of it, which is the whole
of what the arithmetic above says a sphere can never do.

The spheres stay for the few big enough to stand off the crust and catch
the light on their own, which is what Jake's low-angle photographs have: a
stipple everywhere, and a dozen in arm's reach you could point at. Fifteen
thousand over a painted crust was hail lying on snow, so the count is 1600.
They are scattered over the whole tub now rather than gathered into rafts,
rafts having been nine places to put foam on open water.

**It is cut rather than drawn, so it is cut a few times a second and not
sixty.** Spec 0207 moved the rate and the grid again when the foam
started moving; the numbers below are this spec's own.

**It is cut ten times a second and not sixty.** A mesh sent whole to the
card is an upload, and this one is megabytes. What it has to keep up with is
the water under it, whose ripples in a blown tub are a centimetre or two. At
240 cells and every frame the tub ran at fifteen frames a second against the
fifty four it had. At 180 cells and ten a second it costs 1.4 ms of frame
time, measured at the tub with `--cost`: 18.94 ms between frames against a
17.5 ms baseline, and work 6.88 against 6.52. The finer grid is paid for by
the 13,800 spheres the painted face replaced.

## Acceptance criteria

- The crust covers much of the tub and not all of it — `spa::tests::the_crust_covers_much_of_the_tub_and_not_all_of_it`
- Its edge is its own and not the grid's, where a cell-cut mesh's is not — `spa::tests::the_crusts_edge_is_its_own_and_not_the_grids`
- It rides on the water — `spa::tests::the_crust_rides_on_the_water`
- It lies thicker over a jet — `spa::tests::the_foam_heaps_where_the_air_comes_up`
- No bubble hangs over the side — `spa::tests::no_foam_hangs_over_the_tub`
- The painted grain repeats exactly, where a clamped wrap and a cell that does not divide the tile both do not — `spa::tests::the_painted_grain_repeats_exactly`
- The painted grain is bright, and is grain — `spa::tests::the_painted_grain_is_bright_and_is_grain`

## Out of scope

**Lighting the relief.** The mounds are taller than the first build's, steep
enough to show on the crust's own skyline, and they still take almost no
shading: every lamp in the baths is ten metres away and under the water, so
a slope reads as about a twentieth of a diffuse term. What gives the crust
its surface is the painted face, not the light. A light that rakes across
the tub would do it properly and is not this spec.

**Alpha.** Real foam is see-through where it is thin, and the pale water
showing through the film is a good half of what the photographs look like.
Nothing here carries per-vertex alpha, so the crust is opaque wherever it is
drawn at all and its edge is a cut rather than a fade.

**The pool**, which has no foam and wants none.

**Foam a body walks through.** It sits, it breathes with the jets and it
drifts. It does not part round you.
