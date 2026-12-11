# 0225 — The crust's relief meets its grid

**Status:** implemented
**Date:** 2026-12-09

## Goal

Give the foam as much real shape as it can have.

## Why there is anything to fix

Jake, 2026-12-09: *bubbles still look like texture on the water without
their own volume.*

He is right, and the measurement says how right. The painted face's bubbles
are 2.6 cm across (`FOAM_TILE` of 0.42 over `FACE_CELLS` of 16). The crust's
own cells are 12.9 cm. So nothing in the geometry is within a factor of five
of a bubble, and every bubble you see is paint on a sheet whose own shape is
a metre across.

**Bubble-scale geometry is not available at this tub's size.** It would want
a grid of about 1800 across. Spec 0205 already measured 240: 180,000 corners
and 5.8 MB a frame, and the tub ran at fifteen frames a second against the
fifty four it had.

## Behavior

**The crust's ridges are as fine as the grid will carry**, which is about
two and a half cells: 2.4 lumps to the metre is 42 cm of feature over 3.2
cells. The second octave is the part that gave gravel when this was tried at
2.6, because at 1.7 times the first it was finer than a cell and came out as
a spike on whichever cell caught it; at 1.25 times it is 33 cm and still a
shape.

So the foam mass has hollows with shadow in them and its rafts have lumpy
edges. The individual bubbles are still paint, and at this size they have to
be.

## What was tried and taken back out

**A skirt on the raft's edge**, cut while the crust was still thick and hung
down to the water, so a raft met open water as a wall rather than as a line.
It works and it is wrong: cut at one thickness, every side is exactly that
tall, and a band of one height round a raft reads as a block of ice sawn
off. It also gives the raft an outline you can follow, which is the fault
spec 0200 found in cutouts.

## Acceptance criteria

- the crust's shape stays coarser than its grid — `spa::tests::the_crusts_shape_is_coarser_than_its_grid`
- and still covers much of the tub and not all of it — `spa::tests::the_crust_covers_much_of_the_tub_and_not_all_of_it`
- and still stands under the rim it sits in — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`

## Out of scope

- Bubbles with their own volume. At 2.6 cm against a 12.9 cm cell that
  needs either a much smaller tub or relief mapping in the engine, and
  neither is this.
