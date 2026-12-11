# 0224 — A sauna lights its benches

**Status:** implemented
**Date:** 2026-12-09

## Goal

Finish what spec 0223 started: make the sauna read from the bench.

## Why there is anything to fix

Jake sent the room back, 2026-12-09, with no words. Spec 0223's range fix
had lit the walls and the far end, and the two benches were drawn as solid
black slabs with lit front edges.

**The stove's lamp sits 0.89 above the floor and the upper bench's top is
at 1.0.** So the one surface you actually sit on was lit from underneath,
and the lower bench at 0.45 was lit from eleven degrees above the grazing
angle, which is nearly the same thing. A room's only light at bench height
lights no bench.

The same picture had a pale strip hanging the full height of the back
wall. It is a pier, standing `PIER_OUT` proud of the stairwell's wall, with
its face in exactly the plane of the sauna's back timber. Spec 0222 asked
whether the dressing was inside the sauna's air; this one overlaps that air
by nothing at all and passed. Two exposed faces in one plane fight whether
or not either is inside the other.

## Behavior

**A shaded lamp in the corner over the benches**, which is where a sauna's
light is. `lantern_lamp` comes off `lantern_at`, so there is no lamp
without a fitting and nothing to keep in step.

**The room's wall dressing stops at the sauna's outside**, not at the air
it holds. Safe to grow that box here because it is asked only of the dado,
the band, the cornice and the piers: the room's own walls touch the sauna
by design and are not built in that loop.

How bright the lantern is, is a dial. At 0.5 the view from Jake's own pose
read a mean of 57.5 against 28.9 for his picture; it is 0.28.

## Acceptance criteria

- no dressing of the room stands in the sauna's own wall — `spa::tests::no_dressing_of_the_room_stands_in_the_saunas_wall`
- and nothing else of the baths does either, with the sauna's own pieces named by what builds them rather than by their material — `spa::tests::nothing_of_the_baths_stands_in_the_sauna`
- the stove still reaches the far end — `spa::tests::the_stove_reaches_the_far_end_of_the_sauna`

## Out of scope

- How bright the sauna should be, which is Jake's.
- The puffs' hard silhouette. They are drawn as flattened balls, so each
  has a crisp edge; soft steam needs a mesh with a soft edge and that is
  not this.
