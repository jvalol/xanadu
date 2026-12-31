# 0403 A body walks on the ground under it

**Status:** implemented
**Date:** 2026-12-31

## Goal

A figure walking into the hall puts its feet on the hall's floor, not
through it and not above it.

## Behavior

`people::doing` walks a straight line in three dimensions from one stop
to the next. That is right for the two it was written for, which are
flat, and wrong for the one leg in this building that climbs: the way
in through the door ends `valhalla::FLOOR_UP` higher than it starts,
because the hall's floor is a slab of its own standing six centimetres
above the steading's.

Six centimetres shared out smoothly over 2.8 metres is not what the
ground does. The ground is flat, then a step at the slab's edge, then
flat again. Measured along that leg:

| along the walk | the body | the ground | out by |
| --- | --- | --- | --- |
| 0.00 | 2599.980 | 2599.980 | 0 |
| 0.50 | 2600.010 | 2599.980 | +30 mm |
| 0.64 | 2600.019 | 2599.980 | +39 mm |
| 0.71 | 2600.023 | 2600.040 | −17 mm |
| 1.00 | 2600.040 | 2600.040 | 0 |

So the body floats up to 39 millimetres over the grass for the first
two thirds of the walk and then sinks 17 into the planks, which is
what Jake could see.

`valhalla::stands_at` is how high the ground is under a point: the
slab's top where the point is over it, the steading's own level where
it is not. A step, because the floor is a step, and `FLOOR_UP` is well
under `walk::STEP`, so crossing it is a threshold and not a climb.
`stand_them_up` puts a whole round's bodies on it, and it runs after
`people::apart`, which pushes two bodies apart along the line between
them and so can move one off the floor vertically on its own.

Only the hall's rounds need it. The village's are out in the field and
the field is one level.

## Acceptance criteria

- Every stop of every round in the hall was written at the height
  `stands_at` gives it. —
  `valhalla::tests::nobody_walks_into_the_hall_through_its_floor`
- A body walked between those stops and then stood up is on the ground
  under it, over every round and 4000 moments of each. — the same test
- And the walk it corrects is off the ground by more than a centimetre
  somewhere, so the check has something to catch. — the same test

### Verified by hand

- The feet stay on the floor crossing the threshold. Run
  `./stand --pose "-2207.44 2161.18 25.58 2162.52 151.6 -6.9 2021.7"`
  and watch somebody walk in.

## Out of scope

Anything but a step. A stair, a ramp or a slope under a round would
want the ground sampled along the way rather than at a point, and
there is none in this building.
