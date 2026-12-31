# 0400 A seated figure does not go into the bench

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, on a clip of the steading's hall: *parts of the figure clip
through surfaces and they should not.*

Spec 0398 put the body on the bench and left two things hanging off it
that still went in. Both are the same oversight: sitting down moves the
body and nothing that hangs from it was told.

## Behavior

### The cloak rests on the seat

The cloth is cut to hang off a standing body. Seated, the hem went 103
to 133 millimetres below the plank, depending on the build, and hung
there in front of the bench's face.

`Wearing` takes what the cloth is lying on, and `cloak_worn` lays the
hem on it.

**One height is the whole answer, with no bench edge in the model.**
The hem stands 0.27 to 0.30 out from the body, where the draw sits
somebody 0.26 in from the near edge of a bench 1.1 deep: two or three
centimetres of it are past that edge, at the front, which is where the
cloak's own gap is and there is no cloth. An edge would be three more
numbers to keep in step for a fold nobody can see.

**Before the wind rather than after it.** `cloak_blow` only ever
raises a point, because it swings the cloth about the shelf across the
shoulders and a swing from plumb is shorter than plumb. So cloth laid
on the seat first cannot be put back through the plank by any gust,
while a gust can still take the hem up off it. With the seat last the
hem is pinned flat whatever the weather, which passes the clearance
check and is a dead cloak, so the test checks the lift as well.

### The elbows come forward

A seated shoulder only drops by what the body drops to sit, and the arm
is as long as it ever was, so a hanging one reached **142 to 172
millimetres** into the plank: deeper than the cloak did.

`gesture::sitting` folds the elbow. Measured over two hundred builds
and the whole of the seated shift, 0.98 is where the lowest knuckle
comes level with the seat; the fold is 1.12, which is a hand's
clearance past that and a forearm angled down over the lap.

## Acceptance criteria

- Nothing the body is made of goes into the seat: the torso's foot,
  both thighs, both arms and both hands, over two hundred builds and
  the whole of the seated gesture:
  `people::tests::a_seated_body_is_on_the_bench_and_not_in_it`, which
  spec 0398 wrote for the first two and this one widens.
- The cloth does not either, over every wind this building blows, and
  a gust still lifts the hem off the plank:
  `people::tests::a_seated_cloak_does_not_hang_through_the_bench`.

## Out of scope

Cloth against furniture in general. This is a height the wearer is sat
on, not the hall's boxes: a cloak brushing a post or a door jamb is a
different question and nothing has asked it yet.
