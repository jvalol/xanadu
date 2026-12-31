# 0398 A body sits on the bench

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on the steading's hall: *this figure is sitting inside the bench,
not on it.*

## Behavior

### A hip joint's height is not a body's

Spec 0074 put a seated body's hips on the seat, which is the obvious
reading of sitting down and is wrong by the length of the pelvis. The
torso is drawn from `TORSO_FROM`, fifteen centimetres below the hip,
because standing that stretch is the crotch and there are legs either
side of it. Sitting, there is a bench there instead.

Measured: **141 to 160 millimetres of torso inside the bench**,
depending on the build, with the top half of both thighs in there with
it. What was left above the plank was a chest and a head, and the
figure's own legs read as a second figure crouching in front of it.

### Worked out from the pose and not from a constant

The first answer was to rest the thigh's underside on the seat. That is
wrong by seven centimetres, because a seated thigh slopes *down* to the
knee: how far is how far the seat stands above the shin that has to
reach the floor, so resting the hip end buries the knee end.

The second was the torso's foot, which is right for a body of average
height and not for a short one. The slope grows as the body shrinks
under the same bench — 0.94 of the height on 0.52 of bench is
`asin(0.21)` — and the knee goes 36 millimetres under a lift worked out
from the torso alone. The seated shift in `gesture::sitting` tips it
further again, twice a minute.

So `sat_at` asks both, every pose: the torso's foot, and the thigh down
its length and under its own thickness. The lowest of them is what
lands on the seat.

### A bench does not give

Breath rocks a standing body four millimetres either way. On a bench
the down half of that is a backside through a plank on every other
beat, so a seated body takes the lift and not the fall. Half a wave
reads the same.

## Acceptance criteria

- Neither the torso's foot nor either thigh goes into the seat, over
  two hundred builds and the whole of the seated gesture:
  `people::tests::a_seated_body_is_on_the_bench_and_not_in_it`.

## Out of scope

The cloak hangs over the back of the bench and through it. Cloth
against furniture is a different question from cloth against a limb,
and nothing in the building answers it yet.

The knees are spheres, which is Jake's third report from the same
picture.
