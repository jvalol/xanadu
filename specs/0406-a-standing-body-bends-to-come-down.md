# 0406 A standing body bends to come down

**Status:** implemented
**Date:** 2026-12-31

## Goal

Every body on its feet has both of them on the ground, whatever it is
doing with the rest of itself.

## Behavior

Jake, on a clip of the steading: *the feet go through the floor at the
stairs.* And then the rule behind it: *no part of any figure should
ever cross a surface like that, flat rule. not just this clip. i can
see a future where there's a reason so never say never but as a
baseline surfaces should be physically impenetrable to figures.* This
spec is the part of that rule the legs answer for.

### How far a body comes down and how far it bends are one question

`gesture::standing` writes how far the body's middle drops and wrote a
knee bend beside it, by eye, as a separate number. A stoop dips 0.20
and bent the knees 0.46; a lift dips 0.09 and bent them 0.21; the
weight shift in `idle` dips 0.013 and bends the loose knee 0.10. None
of the three pairs is the same squat, and none of them ever had to be,
because the draw put the boot on the ground under the body's middle
whatever the legs were doing. Spec 0405 hung the foot off the end of
the shin, which is where a foot goes, and every one of those
disagreements turned into a boot through the floor. Measured over the
hall's own rounds: a waiting body **20 millimetres** under, one
stirring a pot **55**, one lifting **97**, one stooping to the fire
**216**.

The dip is the account that stands, because it is the thing you can
see. Two bones and the straight line from the hip to the sole is a
triangle with every side known, so `people::legs_for` is the law of
cosines and nothing else: the thigh comes forward, the shin goes back
the same distance, and the foot lands square under the joint it hangs
off. A 0.22 dip is 37 degrees of thigh and 80 of knee, which is a
squat, which is what dropping a fifth of a metre is.

What is left in `gesture` is the only thing that was ever a stance's
own: that the two legs do not bend by the same amount. Those go in as
a difference, and `people::knee_for` takes whatever hip a leg has
ended up with and gives back the bend that still puts that sole on the
ground.

### A difference between two legs can only lift a foot

A loose leg is bent more than the one carrying the body, never less.
Taken the other way it is a leg longer than the ground leaves room
for, and the stoop's own per-leg wiggle is signed: it put **17
millimetres** of one boot under the floor on half the builds it ran
on. The bend a stance adds is clamped at nought, so the worst a
difference can do is lift a foot, which is what a loose foot does.

A hip swung too far forward for the shin to reach back down is the
same case and comes out the same way: `knee_for` clamps, the leg is
short, and the foot is off the ground. A foot through the ground is
the one answer neither of them gives.

### A weight settles you where there is a knee free to take it

`laden` drops the body 12 millimetres for something heavy, which is a
body sinking onto its knees under a load and is right where it stands.
While walking the gait owns the legs: `people::hips` sets the body's
height off whichever leg is planted, and a settle laid on top of that
is 12 millimetres of boot through the ground for the whole walk, with
no joint left that could answer for it. It applies standing and not
walking.

## Acceptance criteria

- Every errand, 60 builds, the whole of a stay, with and without
  something in hand: no sole under the ground. —
  `people::tests::a_standing_sole_is_on_the_ground`
- And a planted foot with a load in hand. —
  `people::tests::a_planted_foot_is_on_the_floor_with_a_load_in_hand`
- A planted foot is still on the floor whatever the build. —
  `people::tests::a_planted_foot_is_on_the_floor_whatever_the_build`
- A seated sole is still on the floor. —
  `people::tests::a_seated_sole_is_on_the_floor`
- A standing figure still shifts its weight from one foot to the
  other. — `gesture::tests::nobody_standing_still_is_actually_still`
