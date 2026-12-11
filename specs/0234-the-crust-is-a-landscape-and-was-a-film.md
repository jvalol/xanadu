# 0234 — The crust is a landscape and was a film

**Status:** implemented
**Date:** 2026-12-09

## Goal

Give the foam real relief, at the coverage Jake already settled.

## Why there is anything to fix

Jake sent a night photograph of his own tub on 2026-12-09 with nothing written
on it. It is the one that matches these baths: lamp-lit, taken from close to
the water, and the foam in it is a landscape. Banks and hollows deep enough to
shadow themselves.

The crust was measured against it and is a film. The median covered point stood
**5.3 mm** of a possible 95, and climbed **1.9 mm** across a cell 129 mm wide,
which is a slope of one in seventy.

## The cube was the cause and its reason did not hold

The height carried `ridge * ridge * ridge`, put there to push the ridge to the
ends of its range so the crust would be mounds with valleys rather than one
depth with a roll on it.

A cube on nought to one does not do that. It pushes towards nought and nothing
else. The comment saying otherwise had been sitting above the line for weeks,
and the first measurement of the thing it claimed to shape disagreed with it.

## Behavior

Squared instead of cubed, `FOAM_THICK` at 0.12. Measured in the same place: the
median point now stands **25 mm** and climbs **8 mm** a cell, six times the
relief, at **46.8%** coverage against the 47% that was there before.

**Coverage had to be held on purpose.** It is not independent of relief: the
crust is cut where its height crosses `FOAM_EDGE`, so raising the height raises
coverage with it. The square alone took it from 47% to 61% and the first
attempt, which also lifted `FOAM_FILM`, took it to almost the whole tub, which
undoes what Jake asked for on the melt. `FOAM_EDGE` moves with the height
scale: 0.010 holds the old contour.

Two tests caught two real faults in the first fit, and both numbers moved
because of them:

- `the_crust_never_stands_higher_than_the_rim_it_sits_in`. At `FOAM_THICK` 0.16
  the crust piled 152 mm over a rim standing 120. 0.12 peaks at 108.
- `every_bubble_stands_on_the_mass_and_none_on_the_water`. One bubble of 24,299
  landed on open water. The shoreline re-check from spec 0231 fired below three
  times `LUMP_FROM`, which was wide enough for a crust that climbed 2 mm a cell
  and not for one that climbs 23. It is now a quarter of the crust's whole
  depth, which is what it can climb over one cell.

`FOAM_BANDS` and `LUMP_FROM` are re-fitted from the new distribution, since
both are absolute depths in metres.

## Acceptance criteria

- the crust does not stand higher than its rim — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`
- no bubble stands on open water — `spa::tests::every_bubble_stands_on_the_mass_and_none_on_the_water`
- the crust's edge is its own and not the grid's — `spa::tests::the_crusts_edge_is_its_own_and_not_the_grids`

## Out of scope

- Relief finer than about 26 cm. The crust walks a 129 mm grid, so that is what
  it can carry. His photograph has bubbles standing on the mounds at a tenth of
  that, which is spec 0231's business and not the mesh's.
