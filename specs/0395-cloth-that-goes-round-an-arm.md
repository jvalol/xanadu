# 0395 Cloth that goes round an arm

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on a clip of the steading: *pieces of the figure move through each
other. they should flow naturally with each other.*

Spec 0394 answered part of that and said so. This is the rest of it.

## Behavior

### It is the arms, and only the arms

Measured over two hundred builds, the whole gait and the whole range an
errand puts a shoulder at: the torso never comes through the cloth, the
legs never come through, and standing still nothing comes through at
all. Two things do.

A stride puts the hand **52 millimetres** out through the side of the
cape, at the wrist. An errand's reach puts as much as **a quarter of a
metre** of forearm through the front panel, because a shoulder goes to
about a radian when somebody is carrying against the gait's 0.23.

Every clearance test before this one asked about an arm hanging still.
`arm_at` says so in its own first line, and it was fair while spec
0076's mantle stopped above the elbow. Spec 0392 took the cloth past the
hands and nothing noticed.

### Cloth does two things, so the cape does two things

You reach *through* a cloak. The panel goes aside and you do not inflate
the cloak: a bulge of twenty-six centimetres at the chest is a balloon.
So the front edge follows an arm that is out in front of the body,
`CLOAK_PUSHED` being the sector where there is an edge near enough to
push. Out to the side there is none, and an arm that opened the cloak
from there would be holding it off the shoulder.

Behind, where there is no edge, the cloth lifts over the limb instead.
That is a largest-of between the cloth's own reach and what the arm
under it needs, with `CLOAK_DRAPES` of soft shoulder on it so the cloth
swells into the lift rather than creasing along its edge.

The limb goes on before the wind. Both only ever move the cloth outward
so either order clears the arm, but the wind turns a point a little as
it lifts it, and a lift worked out after it is worked out on a line that
is no longer the arm's.

### Three things the first build of it got wrong

**A slice across a tilted arm is an ellipse.** An arm swung the radian
an errand asks for is 55 degrees off plumb, where the long way across is
most of a factor of two wider than the arm. Cloth laid to clear the
thickness alone left the middle of the forearm in the air.

**An arm stops at the wrist, and that end is round.** Cloth hanging a
centimetre below the hand is still inside it. Fifty-one of the
sixty-three millimetres left over were the tilt and eleven were this.

**Every height the draw takes is a share of the wearer's own.** `plumb`
multiplies by `build.tall` on the way in, so a shoulder written as a
bare `ARM_FROM` is a tall person's shoulder on a short one, out by eight
centimetres at the ends of the spread, in the direction that reports
more clearance than there is. Three tests were reading an arm's height
off the floor against an unscaled torso, and two of those are older than
the cloak.

### One account of where a limb is

There were three: the draw built it in world terms, the clearance tests
built it again in the figure's own, and this wanted a third. `arm_down`
and `arm_across` are it now, `arm_at` is a wrapper on them, and the
cloak asks the same function the tests do.

The same for the stance. `gesture::stance_of` and `people::joints` were
written out inside `draw_the_people`, and the cloak's mesh is built in
`before_frame`, which is a different place. Two copies would be two
accounts of where somebody's arm is, and the cloth would lie over the
one that is not drawn. Nothing tests the extraction: it is held by there
being one definition of each and a compiler.

## Acceptance criteria

- No part of either arm goes through the cloth, over two hundred builds
  and the whole range a shoulder is put at:
  `people::tests::no_arm_or_hand_goes_through_the_cloth`. Renamed and
  widened by spec 0396, which added the hand on the end of the arm and
  the elbow between its two bones. It was
  `no_arm_goes_through_the_cloth`, and it is the same test asking more.
- The cloth still clears a resting arm and still covers the shoulders:
  `people::tests::the_cloak_covers_the_shoulders`.
- A swinging leg is still held by the coat it is under:
  `people::tests::the_coat_holds_a_swinging_leg`.
- An arm still clears the waist below the elbow:
  `people::tests::an_arm_clears_the_waist_below_the_elbow`.
- The wind still only ever lifts the cloth away from the body, which is
  what lets the limb go on before it:
  `people::tests::the_wind_never_presses_the_cloth_onto_the_body`.

## Out of scope

A walking figure should trail its cape behind it whichever way the wind
is blowing, which is `doing.walked` and the same place in the code.
Offered twice now and not taken up.
