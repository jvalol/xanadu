# 0407 Nothing of a figure is inside anything

**Status:** implemented
**Date:** 2026-12-31

## Goal

No part of anybody on a round is inside any solid in the building,
over the whole of every round, in the steading and in the village.

## Behavior

Jake, 2026-12-31, having just watched a boot go through a floor:
*no part of any figure should ever cross a surface like that, flat
rule. not just this clip. i can see a future where there's a reason so
never say never but as a baseline surfaces should be physically
impenetrable to figures.*

Every fault of this kind so far has been found by him walking into the
room it was in, one at a time, and each fix held one body against one
box. This is the rule written down as arithmetic.

### What the test asks, and what the old one could not

`valhalla::tests::nobody_walks_through_a_wall` asks whether the column
a body occupies overlaps a wall. That is the question walking asks,
and it is blind to everything a body does with its limbs: it steps
over the ground on purpose and over the benches on purpose, and those
are the two surfaces every one of these faults has gone through.

`people::skin` is the other question. It is every point of the torso,
both legs with each bone's own profile, both boots and both arms, in
the body's own frame, walked from the joint angles rather than taken
from the draw, so a draw that hangs a limb somewhere else is a
disagreement rather than a shared mistake. The test places that skin
at each body's place and facing and asks every box in the room, the
floor included.

It found two things.

### A seat is two places and was written as one

`Stop::sits` puts the body's middle `SITS_BACK` behind the bench's
near face, which is spec 0405's perch and is where you *sit*. Standing
there a leg is **111 millimetres** into the plank, and walking in, the
gait swings one **148** through it, for the whole approach, every time
anybody goes to sit down.

A stop you sit at has a place you stand to reach it, which is
`SITS_FROM` in front along its own facing, because you sit with your
back to the bench. The walk runs between the stand points and the stay
slides back onto the seat over `gesture::sat_by`, which is the ramp
`sitting` already settled its fidget in on: one account, or the body
and the pose arrive apart and what that looks like is somebody sat
down in mid-air a pace in front of the bench.

`SITS_FROM` is the trailing boot's own reach plus how far in the perch
is. The shortest stand-off the steading's benches actually accept is
0.455, but that is an accident of where the gait happens to be when
the walk ends, and a number tuned to it would hold nothing.

### The floor is not the only thing with a top on it

`valhalla::stands_at` was the hall's floor slab or the yard. The sill
is the course under each of the hall's walls and stands `SILL_OUT` out
past the floor's own edge, flush with the boards where it crosses the
doorway, because a threshold is flush or it is a wall. So the step up
is at the sill's outer edge and this put it at the slab's: a body
walking past the door stood 60 millimetres low with its leg through
the stone. Two accounts of where the floor stops, and the colliders
held the other one. It reads the boxes now, which is the account
walking reads.

That left the crossing itself. A middle reaches a threshold half a
stride after the boot swinging over it does, so a body that rises when
its middle arrives puts that boot **57 millimetres** through the
stone's outer face. It rises as it reaches one, `people::REACHES_AHEAD`
early, which is what taking a step up is — and only onto a threshold.
The same rule written as "the highest thing under the whole footprint"
carries a body half a metre up the side of the woodpile as it walks
past, and the woodpile is a thing you walk round rather than over.

### What is left open

A bone's lathe ends in a disc square to the bone, so a shin leaning a
seventh of a radian hangs its back rim **15 millimetres** below the
sole the boot sits on, and the boot's own heel closes to a point and
covers nothing. It is spec 0399's fault at the ankle, where there is
no ball to hide the cut end, and it wants one rather than a number
moved. `people::skin` leaves out the part of a leg below its own
ankle, and says so where it does it.

## Acceptance criteria

- No part of anybody in the steading is inside any box up here, over
  the whole of every round. —
  `valhalla::tests::no_part_of_anybody_is_inside_anything`
- Nor in the village. —
  `village::tests::no_part_of_anybody_is_inside_anything`
- A boot reaches no further ahead than the ground is told, and no
  further behind than a seat stands off. —
  `people::tests::no_foot_reaches_further_than_reaches_ahead`
- A body on a round is still on the ground under it, not floating over
  the grass or sunk in the planks. —
  `valhalla::tests::nobody_walks_into_the_hall_through_its_floor`
- And nobody walks through a wall. —
  `valhalla::tests::nobody_walks_through_a_wall`
