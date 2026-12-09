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

**The bubbles are the grain of it.** They are scattered over the whole tub
now rather than gathered into rafts, kept only where the crust is thin, and
sat on top of it. Rafts were nine places to put foam on open water, which is
what foam had to be when a ball was the only thing it was made of.

**It is cut twelve times a second and not sixty.** A mesh sent whole to the
card is an upload, and this one is megabytes. What it has to keep up with is
the water under it, whose ripples in a blown tub are a centimetre or two. At
240 cells and every frame the tub ran at fifteen frames a second against the
fifty four it had; at 120 cells and twelve a second it costs 2.6 ms of frame
time, measured at the tub with `--cost`: 20.11 ms between frames against a
17.5 ms baseline, and work 8.26 against 6.52.

## Acceptance criteria

- The crust covers much of the tub and not all of it — `spa::tests::the_crust_covers_much_of_the_tub_and_not_all_of_it`
- Its edge is its own and not the grid's, where a cell-cut mesh's is not — `spa::tests::the_crusts_edge_is_its_own_and_not_the_grids`
- It rides on the water — `spa::tests::the_crust_rides_on_the_water`
- It lies thicker over a jet — `spa::tests::the_foam_heaps_where_the_air_comes_up`
- No bubble hangs over the side — `spa::tests::no_foam_hangs_over_the_tub`

## Out of scope

**Making the crust's relief visible.** It has ridges and they are built, and
under this room's light they cannot be seen: every lamp in the baths is ten
metres away and under the water, so an eighteen degree change of slope moves
the diffuse term by about a twentieth, and the crust reads as flat white.
Giving it form means a light that rakes across it or a thickness the shading
can read, and neither is this spec.

**Alpha.** Real foam is see-through where it is thin, and the pale water
showing through the film is a good half of what the photographs look like.
Nothing here carries per-vertex alpha, so the crust is opaque wherever it is
drawn at all and its edge is a cut rather than a fade.

**The pool**, which has no foam and wants none.

**Foam a body walks through.** It sits, it breathes with the jets and it
drifts. It does not part round you.
