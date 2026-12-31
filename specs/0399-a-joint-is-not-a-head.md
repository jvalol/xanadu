# 0399 A joint is not a head

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, looking at a figure seated on the steading's bench: *the knees
are balls with some contouring. they should be more natural and less
doll like.*

## Behavior

### They had faces on them

A knee, an elbow, a hand and a fall of hair all borrow the head's mesh,
because a wheel already turned is cheaper than another one. Spec 0388
stopped turning the head and started carving it, with a brow ridge, a
nose, lips and cheekbones, and nothing told the other four.

So every knee in the building had a face on it. The contouring Jake was
reading is a brow and a nose, at knee scale, on both legs of everybody
sitting down.

`egg` is the lathe the head used to be, with no face, and the four of
them take it.

### A hand hangs the whole way below the wrist

The head's mesh runs from its own foot up, because a head stands on a
neck. The hand was placed as though the middle were the origin, half a
hand below the wrist, so half of it was inside the forearm and the
wrist came out in the middle of the palm.

`people::hand_down`, which is what spec 0396 cuts the cloak around, has
always had the hand hanging the whole way. The draw now agrees with it.

Its length carries `built.tall` for the same reason: `hangs` scales
what it drops by the build, so a hand the same size on everybody leaves
a gap at the wrist of a tall one.

### The ball goes on the joint, and is a ball

Scaled evenly off `HEAD_WIDE`, the head's egg comes out half again as
long as it is broad. The knee was that egg, 18 centimetres long on a
leg 12 across, standing on the bend with the rest of it up inside the
thigh.

`people::joint_ball` gives the half-extents instead, and the draw
centres it.

### How far it reaches is the limb's own depth

`cellar::turned` makes a skin with no ends, so a bone finishes on a
flat disc of its own section, and the ball is turned to the *other*
bone. A thigh is `LEGS_DEEP` deeper than it is broad, so its disc comes
at a ball of the limb's width `LEGS_DEEP` long where the ball is only
`1.0`: three tenths of the disc stands out, as a thin lit wedge with a
point on it, along the top of a bent knee.

A ball `LEGS_DEEP` all round swallows it and is a third wider than the
leg, which you can see. A knee bends in one plane, so only that plane
has to reach, and at the limb's depth along and through and the limb's
own width across, a turned bone's rim lands **exactly** on the ball at
every angle: rotating a point of an ellipse about the axis the ellipse
is round in leaves it on the ellipsoid. The number is the limb's depth
rather than one picked until the wedge went away.

An arm is round, so its elbow is a sphere.

### And one in the hip, which had no ball at all

`thigh_profile` finishes on `limb_wide(1.0)` rather than on nothing, so
the top of the thigh is a ring you can see in through. Standing, the
torso is over it; sitting, the thigh swings forward out from under the
torso and takes the hole with it.

### The elbow read the table at the wrong end

An elbow and a knee are the one joint this body has, `1.0 - KNEE_AT`
down the limb. The elbow read `KNEE_AT`, which is the mirror of it and
six per cent thin.

## Acceptance criteria

- No bone's cut end stands out of the ball in its joint, over the whole
  fold of a knee, both bones, and both the leg's section and the arm's:
  `people::tests::no_bone_stands_out_of_the_ball_in_its_joint`.

## Out of scope

The cloak hangs over the back of the bench and through it, which spec
0398 left open: cloth against furniture is a different question from
cloth against a limb.
