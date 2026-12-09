# 0209 The foam boils, and its bubbles pack

**Status:** implemented
**Date:** 2026-12-08

## Goal

The crust is bubbles against bubbles, turning over where they stand.

## Why there is anything to fix

Jake, 2026-12-08: *another clip, and progress here, but it looks like a
field of gravel moving transversally.*

Two faults in one sentence, and both of them undo an answer given earlier
the same day.

### Gravel, because the bubbles were scattered rather than packed

Three rounds went into softening the painted face and all three missed why.
The picture was discs of foam laid over a plain: each bubble separate, each
with its own shadow around it, ground showing between them. **Evenly sized
discs lying apart on a flat ground are gravel whatever you shade them
with**, which is why softening the shading kept not working.

Foam has no ground. Every point of it belongs to some bubble, and what shows
between them is the film where two meet.

### Transversal, because the field only slid

Spec 0207 answered *the bubbles look static* by moving the whole pattern
sideways at 0.60 m/s. That is the one kind of motion in which nothing
changes: no clump forms, none breaks up, the sheet simply travels. Paired
with a rigid grain travelling with it, a textured sheet sliding past is a
conveyor belt, which is exactly what Jake named.

## Behavior

**The painted face is the lattice itself.** `spa::face_at` gives each texel
to whichever jittered middle is nearest, out of a lattice of 16 texels, and
the dark lines fall out of that rather than being drawn. Middles carry a
weight, squared so most bubbles are small and a few are big.

**The film is measured off the Voronoi edge and not off the dome.** How far
a texel is across its own bubble makes a dark band as wide as the bubble's
shoulder, and every cell outlined that way is a net, or cracked mud. The gap
between the nearest middle and the next is nought exactly where two bubbles
meet, so the line is as thin as a film should be while the dome stays broad.

**The field boils.** `spa::churning` reads the lumps at a slice of time and
eases to the next, so they swell and go where they stand; `spa::churnier`
stacks three sizes, the finer ones turning over faster. `FOAM_BOIL` is 0.85.
`FOAM_DRIFT` drops from 0.60 to 0.16, a current under the boil rather than
the motion itself.

**One tile covers 0.85 m rather than 0.6**, so a bubble is about 5 cm.

Costs nothing: 18.30 ms between frames at the tub, against 18.09 before.

## Acceptance criteria

- The foam moves, and with the boil off the drift alone does not carry it — `spa::tests::the_foam_moves_and_its_grain_moves_with_it`
- Its grain travels exactly as far as the crust drifts, where a grain pinned to the room travels nothing — the same test
- The painted grain still tiles with no seam and is bright and varied — `spa::tests::the_painted_grain_repeats_exactly`, `spa::tests::the_painted_grain_is_bright_and_is_grain`

## Out of scope

**A bubble that pops.** The sheet of bubbles is one picture and holds still
within itself; what boils is the crust's shape, not the paint on it.

**Whether this is foam.** Three attempts have now been called gravel, and
the test that a sheet reads as foam is Jake looking at it.
