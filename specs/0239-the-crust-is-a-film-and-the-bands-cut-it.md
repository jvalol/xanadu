# 0239 — The crust is a film and the bands cut it

**Status:** half superseded on 2026-12-10 by [0240](0240-the-crust-is-see-through.md).
The cause this spec found is the cause, and 0240 is built on it; the fix is
undone. Shaping the paint to miss every cut was the answer while the crust was
opaque, and the crust is drawn see-through now, so there is no cut to miss and
the melt that shaping cost is back. The skin and its colour stay. The two tests
cited below went out of the suite with `face_clear`.
**Date:** 2026-12-09

## Goal

Calm foam reads as a milky film carrying a few beads, and no band of the
crust leaves a texel part way, which the engine draws worse than either
end.

## Why there is anything to fix

Jake, 2026-12-09, with two clips of his own tub: *in calmer areas it
should look like this*. The paint was caps and holes at every depth, so
every part of the crust read as the same gravel. Three goes at giving it
a skin all came back with a line of black speckle along every drift, and
each was reverted.

The cause is not the paint. `skin_tint` is opaque, so the crust takes the
cutout path in `mesh.wgsl`: a fragment over `CUTOUT` writes depth like a
solid one, hides the water behind it, then puts back only its own share
of the colour. A texel caught part way by a band's cut is drawn darker
than either leaving it out or drawing it whole.

Four things were ruled out first, each with a run rather than an
argument: the twelve thousand standing bubbles, the shadow the crust
casts, the mask multiplier, and the mip chain, which has averaged by
coverage since xanadu's leaf. The paint itself was cleared by drawing the
sample straight out, opaque, which has no dark texel anywhere in the
crust. Taking the draw off the cutout path took the black to the count of
a frame with no crust in it at all.

The lace was never hitting that range, because its alpha was nearly
nought or nearly one almost everywhere. A skin is what put values in
between.

## Behavior

The paint is the skin the caps sit in, not the caps alone. A cap covers
what it covers, per `FACE_THROUGH`; under it `Bubbles::skin` is a churn
of its own, so the skin breaks into islands as it thins rather than
fading everywhere at once. Fading is the one thing that puts every texel
part way.

`face_clear` then moves the painted alpha clear of all four cuts. Each
band's cut spans `FOAM_MELT`, now 0.01 and a step rather than the old
0.26 that ate a bubble's rim before its middle. The window is a level
wider than the cut at each end, and so is what a value inside it is moved
to, because the picture is eight bits and rounding moves a value by up to
half a level either way.

Colour is mixed by how much of the texel a cap covers, since the skin is
under the cap and what you see is whichever is there, and it is floored
at `FACE_SHADOW`: foam has no holes in it, only shadows, and the paint's
dark was nought.

The deepest band cuts at nothing, so the film is whole where the crust
has depth. The shoreline band cuts above the skin's own top, so the
thinnest crust is caps and nothing else.

Measured at Jake's pose, the near crust goes from 0.39% of its pixels
very dark to 0.03%, against 0.42% for the same frame with no crust drawn
at all, and from 9.48% pale to 15.35%.

## Acceptance criteria

- no band leaves any of the paint part way — `spa::shaped::no_band_leaves_the_paint_part_way`
- the skin never reaches the shoreline band's cut — `spa::shaped::the_shoreline_is_caps_alone`
- the deepest band is a whole film and the shoreline is mostly water — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- the bands still run thinner and hungrier — `spa::tests::the_crust_melts_into_the_water_rather_than_stopping`

## Out of scope

The crust is drawn as a binary cutout, so its edge is hard: at the
shoreline it reads as chips rather than a soft fade. That is the cost of
the engine drawing a part-way fragment badly, and the alternative is to
make the crust a translucent draw. Tried once: it clears the black
exactly and the crust then loses to the water it sits a centimetre above,
which is a depth and ordering question nobody has specced.

A handful of black texels survive, 0.03% of the near crust. They are the
sampler filtering between a whole texel and a hole at an island's edge,
which is a ring a pixel or so wide and the only thing left the paint
cannot answer for.

`foam_face`'s doc comment had been left attached to `face_at`, with no
blank line between them, so one function's reason sat on another. Moved
here rather than in a commit of its own, because it is three lines in the
block this change rewrites.
