# 0307 The rock is walked up too

**Status:** implemented
**Date:** 2026-12-19

## Goal

A body that walks down the rock's courses into the field can walk back up
them. It could not, at some places along them and not others.

## Why

Jake asked for it by name. It has been on the open list since 2026-12-16,
when it was found while filling the pad and written into a comment on
`base::tests::the_terrace_is_walked_on_and_off` rather than asserted: *a
body walked south from the field stops at the rock's outer courses and
stands on the field's own patch inside them*, at z 88.55, and it did that
with the fill and without it.

**It is the walk and not the rock.** `base::OUT`'s doc says the fall is
walkable because the rock's gradient is about a third against
`walk::RAMPS` of 0.6, and `COURSES`' says no course is a step because a
tenth of the fall is a quarter against `walk::STEP` of 0.42. Both are
true. Neither is the number that decides it.

The number that decides it is `walk::rides(asked)`, which is how far the
ground may stand over your feet and still be ground you are set down on:
`RIDES` 0.1 plus `RAMPS` times the distance you asked to cover this frame.
At a walk that is 0.05 of a metre a frame, so the reach is 0.13. The
rock's courses at the north face rise 0.141.

**Seven millimetres.** The tread ahead stood seven millimetres over the
top of the window the ground-stick searches, so the search carried on down
and found the next thing under the body, which is the world's own ground
four tenths of a metre below the course it was walking on. It set the body
there, inside the rock, and then did it again every frame, which is the
walking on the spot Jake could not get out of.

**A sphere is what hid it.** A rise in that state is supposed to be
climbed rather than ridden: you are stopped by the riser, `over_a_step`
lifts you, and the climb is paced by `CLIMBS`. A sphere meeting a 0.14 lip
does not stop. It rolls up the edge and covers 0.0498 of the 0.05 it asked
for, which against `BLOCKED` of 0.995 is not blocked, so the step was
never asked for. The gap between what stops you and what you can be set
down onto is a hole, and anything that rises into it drops you through
itself.

It is not a place. Of the six x first tried along the north face, two
stalled and four did not; walking the same line from a start three
centimetres higher got up. Where the body's feet happen to be when it
arrives at the riser is what decides it.

## The thing that decides the whole of it

**The ground-stick never sets you down past a riser you are standing
against.** One more `standing_at`, at the same spot, between the window's
top and `STEP`: if there is a top up there and the ground found is below
your feet, the height is left alone. One frame later the body is further
into the riser, is properly stopped by it, and climbs it the way
everything else in the building is climbed.

Nothing is tuned. No constant moved. `RIDES`, `RAMPS`, `STEP`, `BLOCKED`
and `CLIMBS` are all as they were, and the fix is a rule rather than a
number: you are never set down below something you are inside.

## Behavior

- The rock is walked up from the field at every point along the faces that
  have courses, and down as before.
- The west face is still a bluff, per `base::CLEAR_OF_THE_BRIDGE`, which
  is on purpose and is not this.
- Nothing else in the building changes. A body in the open, on a stair, or
  on a floor has no top within a step overhead, so the extra question is
  answered no and the stick does what it did.

## Acceptance criteria

- A body dropped in the field twelve metres out from the rock's north rim
  and walked inward ends up on the pad, at nine places along that face. —
  `base::tests::the_rock_is_walked_up_from_the_field`
- And off it and out, as before. —
  `base::tests::the_terrace_is_walked_on_and_off`

### Verified by hand

- Walking up the north courses from the meadow does not stall. — walk it.

## Out of scope

**The courses' own rise.** Making each one shorter than `rides` at a walk
would hide this rather than fix it, and would hide it only for this rock:
`base::courses` is what the pond's verge is cut with too, and the next
thing built with a shallow riser would find the hole again.

**`BLOCKED` at 0.995.** A sphere that covers 99.6% of what it asked for is
not stopped, and whether that threshold is right is a question about every
lip in the building rather than about this one. Nothing here depends on
the answer.
