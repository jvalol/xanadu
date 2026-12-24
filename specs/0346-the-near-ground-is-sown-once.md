# 0346 The near ground is sown once

**Status:** implemented
**Date:** 2026-12-24
**Built:** 2026-12-24. The village frame goes from 13.90 milliseconds of work
to 10.29, and its describing from 6.90 to 3.33.

## Goal

Draw the tufts, flowers and litter standing round you without working out
where they stand again every frame.

## Behavior

`field::cover` tries seventy-seven things in a cell: seven flowers, thirty
tufts and forty pieces of litter. For each one it asks whether the globe
bears it there, whether anything grows there, whether it is standing on the
pad, and then whether it is on the village, the way to the village, the
bridge's abutment, the ledger, the pond, the plank bridge or the brook. Of
the seventy-seven, about fourteen are kept.

None of those answers change while you walk about, and the drawing was
asking all of them every frame: in the village, 3.57 milliseconds of a
13.90 millisecond frame, to produce 527 things. That is the fault spec 0138
found in the trees and fixed only for the trees, one function away, where
it was worth two and a half times as much.

So the cover is sown where the trees are sown, in `sow_the_cells`, which
runs at the top of the drawing and holds `&mut self`. A cell is worked out
the first time it comes within `COVER_REACH` and read every frame after
that.

**What is kept is what is near enough to walk back to**, which is where
this parts company with the trees. A cell holds a handful of trees and most
hold none, so spec 0138 keeps every cell it has ever sown and bounds itself
by the world: 62,500 cells in a lap, most of them empty. The cover is
fourteen things in every cell there is, so a walk round the world would be
a megabyte of them every hundred metres. Each frame drops the cells further
off than three times the reach they are drawn at, which leaves about three
hundred: walking a cell's width and back sows nothing twice, and the edge
of what is kept is two cells beyond anything being drawn.

A cell that is somehow not sown is still worked out where it is drawn,
which is what the trees do and means the drawing never depends on the
sowing having run.

## Acceptance criteria

- A cell within reach is sown, and what is sown is what `field::cover`
  would have said. — `tests::the_near_ground_is_sown_once_and_read_after`
- Sowing twice from the same place works nothing out twice. —
  `tests::a_cell_already_sown_is_left_alone`
- A cell walked well away from is let go of, and one just outside the reach
  it is drawn at is kept. — `tests::the_cover_is_let_go_of_behind_you`
- Indoors nothing is sown at all. — `tests::nothing_is_sown_from_indoors`
- Near and far mean the same thing to the keeping and to the asking. —
  `field::tests::within_measures_from_the_cell_s_middle`

### Verified by hand

- The field looks the same as it did. — the gate's picture tests draw it
  from the garden, the field and the village, and they pass unchanged.
- The frame is three and a half milliseconds lighter. —
  `./target/release/xanadu --go village --at 0.25 --day 3600 --sky fair
  --cost --picture-for 8 --picture-to /tmp/plate.png`, and read the
  describing figure that engine spec 0161 prints.

## Out of scope

The trees' own cache, which spec 0138 bounds by the world rather than by
the walk. It is a handful of things a cell and nothing has shown it costing
anything, so it stays as it is until something does.
