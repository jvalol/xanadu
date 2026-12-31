# 0396 A limb is a string of balls

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on the steading: *now do the hands, they also pass through the
cloak.*

## Behavior

### A hand is seventeen centimetres more limb

Spec 0395 took an arm as a straight stick from the shoulder to the
wrist. The thing drawn is two bones with an elbow between them and a
hand hung off the end of the forearm, and `HAND_LONG` is 0.175 against
an arm of 0.496. So the clearance stopped a third of the way short of
the end of the limb.

Measured with the hand in the model and the lift still blind to it, the
cloth sits **40 millimetres inside the hand** at a stride.

The elbow matters for where that hand is rather than for the bones: an
errand bends it half a radian, and a straight stick puts the wrist
somewhere the wrist is not.

### A string of balls, which drops two of 0395's cases

Spec 0395 asked where the limb crossed each ring's height. A slice
across a leaning cylinder is an ellipse, so that wants the thickness
over the cosine of the tilt, and the end of the limb wants a round cap
written out as its own case. Both were in 0395 and both are gone.

The tilt term runs away. An arm with its elbow out is most of the way
to level, where the widening goes to six times the arm and the cape
would balloon round nothing.

A ball has no tilt. Its slice at a height is exact arithmetic, the ball
on the end of the string *is* the round cap, and a bend in the limb is
just where the next ball sits. Sixteen down the two bones and eight
along the hand: the cloth scallops between them by under two
millimetres against the twenty-four of `CLOAK_OVER`.

They are worked out once a wearer a frame, in `Wearing::on`, rather than
once a stitch.

### Both halves are held, separately

Turning the lift off leaves 51 millimetres of arm through the cloth.
Lifting the bones but not the hand leaves 40 of hand.

The front edge going aside is the other half and the clearance test
cannot see it, because the lift will clear a reaching arm too, by
tenting the cloth over the forearm. With the edge turned off, build 0
stands **0.479 out where it stands 0.297 at rest**, and over the range a
shoulder is put at the cape reaches 1.87 times its own width. That is
what `a_reach_does_not_blow_the_cloak_out` is for.

Three heights up the cloak missed it, and the test says so where it
sweeps eleven: none of the 1.28 at the pose it checks is at a quarter,
a half or three quarters of the way up.

An arm swung *behind* the body does tent the cloth, by about 1.29, with
the edge on or off. There is no front edge back there to push, and
cloth over an arm behind you is a tent.

## Acceptance criteria

- No part of either arm or either hand goes through the cloth, over two
  hundred builds and the whole range a shoulder and an elbow are put
  at: `people::tests::no_arm_or_hand_goes_through_the_cloth`.
- A reach pushes the panel aside rather than inflating the cloak:
  `people::tests::a_reach_does_not_blow_the_cloak_out`.
- The cloth still clears a resting arm and still covers the shoulders:
  `people::tests::the_cloak_covers_the_shoulders`.

## Out of scope

What somebody is carrying. A pail, a log and a sack are drawn in the
hand and none of them is in the model, so a cloak will go through a
load the way it went through a hand.

A walking figure should trail its cape behind it whichever way the wind
is blowing, which is `doing.walked` and the same place in the code.
Offered three times now.
