# 0237 — The pool lights its ceiling too

**Status:** implemented
**Date:** 2026-12-09

## Goal

One grid and one reach for the lamps a basin throws up into the room, so
the ceiling over the pool carries the water's green the way the ceiling
over the hot tub does.

## Why there is anything to fix

Jake, 2026-12-09: *the ceiling above the hottub looks good but the pool
should have the same treatment.*

The two basins had two sets of numbers answering one question, and they had
drifted exactly as far apart as the two basins' histories. The pool's six
lamps reaching three metres were fitted when it was eight by five. Spec
0201 made it twenty-five by fifty and the six stayed, which left one lamp
to two hundred square metres of water, each reaching three metres at a
ceiling three and a half above it. Nothing of the pool's light touched its
ceiling at all.

That is the same fault spec 0214 found on the tub and fixed there: a count
fitted to a small basin, left behind when the basin grew. Fixing the tub's
half of it and not the pool's is what two lists of one thing do.

## Behavior

`spa::GLOW_STEP` and `spa::GLOW_RANGE` are one step and one reach for both
basins, and `spa::glow_grid` is one account of the arithmetic, called by
`spa::glow` and `spa::tub_glow`. Each basin takes as many lamps as its own
size asks for at that step: the pool eighteen, the tub four.

The reach is set by the ceiling. `TALL` is 4 m over a floor these sit a
freeboard and `GLOW_UP` above, so a lamp has 3.28 m to climb. Three never
touched it, seven does, and the disc seven cuts out of the ceiling is 12.4
m across, which at a 9 m step overlaps its neighbours.

## Acceptance criteria

- a lamp over either basin reaches the ceiling and leaves no gap — `spa::basin_glow::a_lamp_over_either_basin_lights_the_ceiling_without_leaving_a_gap`
- both basins take the same grid — `spa::basin_glow::both_basins_take_the_same_grid`

## Out of scope

The point light cap. The baths already asked for six more than the 128 the
scene carries before this, and ask for twelve more after it, so twelve of
the least relevant lamps in the room are dropped each frame rather than
six. A step of 12.5 holds the old number and leaves the ceiling nearly
dark, so this is a real cost and not a free one. What it wants is a bigger
cap or a better cull, in the engine, which nobody has written a spec for.

How bright each basin's are. The pool's 0.40 and the tub's 0.34 are two
answers to a question that could reasonably have two, unlike the step and
the reach.
