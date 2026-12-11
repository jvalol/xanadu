# 0251 — The crust cut takes two frames

**Status:** implemented
**Date:** 2026-12-10

## Goal

Finish the chop.

## Why there is anything to fix

Spec 0249 stopped the baths' three rebuilds landing on one frame, and Jake
played it and said it still felt a bit choppy. He was right, and the number
spec 0249 left out is why: it costed the crust at 2.94 ms and the bubbles
at 1.80 and said the upload had never been timed.

Timed, on an offscreen renderer with the real crust padded the way the game
pads it: 39,327 vertices and 83,010 indices, **1.54 ms a cut**.

So a crust frame is 2.94 plus 1.80 plus 1.54, which is 6.28 ms on top of
the 10.8 the baths take on the card. A sixtieth is 16.7. Every crust frame
was over, fifteen times a second, and one rebuild a frame cannot help when
the one rebuild is itself over budget.

## Behavior

The bubbles are their own slot in `spa::what_to_cut`, so the crust cut is
two frames. The worst frame carries 4.48 ms rather than 6.28.

They are cut at `foam_cut_since`, the moment the crust was cut at, and not
at the current `since`. The frame they are delivered on moves; the field
they are read off does not, so they still cannot stand where the crust no
longer is.

`FOAM_RATE` is 15 rather than 18, because a cut now wants two of the sixty
frames a second. Eighteen wanted 36 beside the grain's 10 and the net's 11,
and 57 of 60 sounds like room and is not: the two halves of a cut come due
on the same tick, so they bunch, and over a measured minute the net got 600
of its 660. The test is what said so. Fifteen wants 51 and passes with
slack. A fifteenth of a second is 1.3 mm of lag by `FOAM_RATE`'s own
arithmetic rather than 1.1, on a crust five centimetres thick.

## Acceptance criteria

- none of the four falls behind — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`

**The two frames are one again.** This spec put the lumps on the frame
after the crust because the pair measured 6.28 ms. Spec 0261 split the
cut over threads and took it to 1.9, and spec 0262 spent that: the crust
is cut every frame and the lumps land beside it. The pair is 4.4 ms now,
which is the number this spec was written against, read the other way.

## Out of scope

- Splitting the crust's four bands, which is the next thing to come off if
  4.48 ms is still too much. It is a bigger change than this one: the bands
  share a high water mark each and the engine gives a grown mesh a new
  range, so handing them out one a frame is five slots a cut and `FOAM_RATE`
  would have to come down again.
- The baths' lighting, which is a separate fault found the same afternoon
  and is Jake's to call.
