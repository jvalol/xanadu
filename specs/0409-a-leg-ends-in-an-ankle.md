# 0409 A leg ends in an ankle

**Status:** implemented
**Date:** 2026-12-31

## Goal

Nothing of a shin is under the sole of the boot on it.

## Behavior

Jake, 2026-12-31: *fix the ankle too.* This is the one thing spec
0407 left open, and it is spec 0399's fault at the last joint that
never got the ball that spec gave the others.

A bone here is a lathe, and a lathe ends in a disc square to its own
bone. `limb_wide` left the shin 62 millimetres across at the ankle,
the boot sits with its sole on that joint, and the boot's own heel
closes to a point, so a shin leaning back three quarters of a radian
hung the back of that disc **15 millimetres under the sole** with
nothing over it. At the knee and the elbow there is a ball exactly the
size of the rim, which is what
`no_bone_stands_out_of_the_ball_in_its_joint` holds. At the ankle
there was nothing.

**The bone closes to a point and the ankle carries the bulk.** The
shin tapers to nothing, which is what it did before there was a foot
under it, and the comment where that was changed says why it was: a
point over a flat sole read as a tile lying beside a leg rather than
the end of one. What a leg ends in is an ankle, so now there is one,
and it has the width the bone gave up.

The ball is **level and sitting on the sole**. The foot stays level
whatever the shin does, which is what an ankle is for, and this is the
same joint: turned with the bone it would swing its own underside
through the floor, which is the fault it is here to fix. Its middle is
a half-height over the sole, so the lowest point of it is the sole
exactly, at any lean.

**Over a third of the shin, and not the last twentieth of it**, which
is spec 0046's own rule arriving from the other side. The fault needs
far less: a thirteenth clears the sole to a lean of 0.90 radians
where a leg with its foot on the ground reaches 0.75. What asks for
the rest is that a point reached over a short stretch is a chamfer
and not an ankle. `a_leg_is_not_a_log` reads how far up the shin is
already half as wide as its calf and wants that above a quarter, and
a pointed ankle halves the width it measures against, so the taper
has to carry a good deal more of the leg than the clearance does.
0.35 puts the crossing at 0.268. That test caught the first attempt
at this, which went in at a thirteenth and made the ankle a chamfer.

## Consequences

`people::skin` has no exclusion in it now. Spec 0407 could only put a
figure's whole surface to every box in the room by leaving out the
part of a leg below its own ankle; that part no longer reaches below
it, so the test that walks the steading and the village asks about all
of it. Taking the taper out fails the general test at 15 millimetres,
which is the number Jake was told was still open.

## Acceptance criteria

- No part of a shin is below the sole, as far as a leg leans, and no
  leg with its foot on the ground leans further. —
  `people::tests::no_part_of_a_shin_hangs_below_the_sole`
- And the narrowing is still one you can see rather than a chamfer,
  which a pointed ankle makes a harder bar than it was. —
  `people::tests::a_leg_is_not_a_log`
- And nothing of anybody, the ankle and the whole of both legs
  included, is inside anything in the steading or the village. —
  `valhalla::tests::no_part_of_anybody_is_inside_anything`,
  `village::tests::no_part_of_anybody_is_inside_anything`
