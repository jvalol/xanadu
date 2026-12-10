# 0246 — The bubbles are off the grid

**Status:** implemented
**Date:** 2026-12-10

## Goal

Take the crust's own grid out of the scatter of bubbles standing on it.

## Why there is anything to fix

Jake, on a clip, 2026-12-10: *the bubbles have weird angular structure to
their clumping.*

`lumps` walks the crust's `FOAM_CELLS` grid and throws up to
`LUMP_PER_CELL` bubbles into each cell. Jittered inside their own cell and
never leaving it, that is a stratified sample, and a stratified sample has
the grid in it: every cell holds about the same number of bubbles and none
of them reaches its neighbour, so what comes out is rows 12.8 centimetres
apart however well each cell is shuffled. Counted, 1621 occupied cells held
between one and seven bubbles with the mass of them on three or four, which
is far too even to be a scatter.

There was a second, smaller one on top of it. The crust's depth was read at
the cell's corner and answered for all seven, re-read at the bubble only
near the shore, so a bubble thrown toward the cell's edge was judged by a
reading up to half a cell away. Where the crust's edge ran through a cell
that bias showed as a one-fifth dip in density along every cell boundary:
a faint grid of gaps.

The clump field was read at the corner too, for the same reason. That one
turned out to matter least: moving it to the bubble moved 0.12% of the
frame, because a cell is 12.8 cm against a clump field whose own lumps are
77, so the reading barely changes across one.

## Behavior

`LUMP_THROW` is how far out of its own cell a bubble may go, in cells, and
it is 1.0. Nine cells now reach any given point, so there is no row left to
see. Measured over both axes, the middle of a cell held 1.21 times what its
edge did before and 0.93 after.

Both of the readings a bubble is judged by, the crust's depth and the clump,
are taken where the bubble stands. The corner is still read first, because
that is what skips the open water for nothing, but it no longer answers for
anything standing away from it.

It costs 0.106 ms a cut, 1.687 to 1.793, which at `FOAM_RATE` is under two
milliseconds a second of one core.

## Acceptance criteria

- the bubbles do not lie in rows on the crust's grid — `spa::tests::the_bubbles_do_not_lie_in_rows`
- and none of them stands off the crust — `spa::tests::no_bubble_stands_on_open_water`

## Out of scope

- The crust's own surface, which is a mesh on the same grid and has 12.8 cm
  facets. Nothing has been reported about it and the bubbles cover it.
- `FOAM_CELLS` itself. A finer grid costs a build and an upload a cut, which
  is what spec 0200 already measured and settled at 140.
