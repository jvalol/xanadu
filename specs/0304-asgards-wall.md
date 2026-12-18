# 0304 Asgard's wall

**Status:** implemented
**Date:** 2026-12-18

## Goal

Give the place at the top of the bridge an edge, and in doing so give it
its name. Jake, 2026-12-18: *I want to keep expanding the nordic theme.
like where do you think asgard could fit in?*

It fits by being named. The myth gives Valhalla as Odin's hall *inside*
Asgard rather than as a place beside it, and what stands up here is
already a longhouse with its steading round it on a ball of its own. That
is Asgard, and `valhalla` is the hall in the middle of it. What a realm
has that a farmstead does not is a boundary.

## Behavior

A coursed stone wall stands on the edge of the steading's ground, with a
gap where the bridge lands. The courses step cleanly down to that gap
from both sides, and the next blocks are stacked and squared beside it.

**Unfinished and not ruined**, which is the whole of the difference from
spec 0303's hall on the terrace and the reason the two are worth having
in one world. Asgard's wall in the myth was built by a giant mason who
was to have it up in one winter and was cheated of his payment with three
days and the gateway still to go. So this one ends in a stair of courses
rather than a broken face, is square at every corner rather than
weathered at all of them, and what lies beside it is dressed stone
stacked the way a mason stacks it rather than rubble lying where it fell.
The two readings are a few centimetres of geometry apart: a block on its
own in the grass is rubble, and the same block squared up on five of its
fellows is work in hand.

**And the far side is open, which is the other thing a winter runs out
of.** Each run comes from its east corner and dies out before the west
edge, in the same stair of courses the gateway ends in, so the wall is
unfinished in two places rather than one. This is Jake's call, made on
2026-12-18 against sealing it: the steading stands on a ball of its own
that spec 0298 lets you walk right round, and a closed ring would have
turned every metre of that into a thing to look at. The way out onto the
planet is the stretch the mason never got to, and the way back in is the
gateway.

**It is the bridge's own story told again in stone.** This building hangs
on a crossing you see unfinished from the first minute with a debt behind
it, and the wall says the same thing at the far end of it without a sign,
which is what spec 0036 asks of everything here. You arrive through the
one hole the mason never closed.

**The same course as the hall on the terrace.** `carpet::stone_box` and
`carpet::stonework`, moved there from `ruin` for this: two walls built out
of one picture is the point rather than a coincidence. `WALL_UP` is
sixteen courses, 5.07, and `THICK` is four, 1.27. From the gate the far
side of the yard is thirty metres off across a ball that has already
dropped 6.4 metres by then, so anything shorter reads as a kerb.

**On the brink and not set in from it.** The ground is the one slab
`valhalla::ground` answers, and the wall stands on its edge: a wall with a
ledge outside it is a parapet with a walk nobody should be on, over a drop
onto a ball that is already curving away.

**Cut into pieces, because a box cannot curve.** The same argument as
`valhalla::GROUND_TILE`, sharper here: a run is forty-six metres and laid
as one box on a ball of eighty it would stand three metres clear of the
ground at its ends. `PIECE` is twelve courses, 3.8, which is also the bay
the ruined hall is set out on, and the pieces lap by `LAP` 0.6 because two
of them tilted a bay apart open a wedge of 0.24 at the top of the wall.

Every other piece is a `HAIR` smaller on both faces and on its top. A lap
of two boxes of one section is not a lap: inside the overlap both outer
faces stand in one plane and both tops in another, which is this
building's oldest fault and which showed here as a speckled line up the
wall every 3.8 metres. Thinned, the inner piece is wholly buried. What it
leaves is a 4 millimetre step at the end of each lap, which catches the
light as a hairline.

**The gateway is the landing's width and two metres.**
`bridge::LANDING_WIDE` is 10 and the landing laps a metre in over this
ground, so a gap of exactly the landing would put a jamb under the end of
it. The gate of spec 0058, with its riddle, still stands in the opening on
the landing's own parapet: the gods hung a gate in the hole the mason
left.

**The stair down to it** is `STEPS` 6 of `STEP_LONG` four courses,
dropping `STEP_DOWN` two courses each, which takes sixteen courses down to
`JAMB_UP` four. A stub at the knee rather than nothing, so the gateway has
jambs you can see were begun. A wall left by a mason who stopped ends this
way because that is how a course is laid, each one running a little
shorter than the one beneath it; a clean vertical stop reads as a wall
somebody knocked a hole in.

**One mesh and not one a piece.** Everything else up here goes through
`valhalla::rides` at draw time, which is right for a handful of boxes and
is sixty draws for a wall. `bridge::rides_on_top` is a rigid map of the
whole flat plan, so `asgard::mesh` does the doming once at build time, per
box, and leaves the carry onto the big world to one transform at the draw.
The vertices come out written from `bridge::top`, which is the point that
map is hung on.

**`aim::ASGARD_STONE` and not the hall's tone.** `VALHALLA_WALL` is 0.27
and weathers dark under a turf roof; this is dressed stone that went up in
one winter, and it is the one thing in the steading seen against gold
cloud rather than against the hall, so a tone near the hall's would read
as a shadow on the sky.

## Acceptance criteria

- Nothing of the wall stands in the way in, which is the landing's own
  width from the brink and a stride into the yard. —
  `asgard::tests::the_bridge_lands_in_the_gap`
- All of it is on the steading's ground, which is read off the bridge's
  top and can move. — `asgard::tests::none_of_it_hangs_off_the_ground`
- The courses come down to the gateway in a stair, with the lowest piece
  at the jamb and no step skipped. —
  `asgard::tests::the_courses_step_down_to_the_gateway`
- Every piece of it stands a whole number of courses high. —
  `asgard::tests::it_is_laid_in_whole_courses`
- The far side is open, by as much as the gateway is wide, so the ball
  under this place stays walkable. — `asgard::tests::the_far_side_is_open`
- You can still walk out of the steading and round the ball, and walk
  home in through the gateway. —
  `tests::you_can_walk_round_the_side_of_this_ball`,
  `tests::walking_home_across_this_ball_turns_nothing`

### Verified by hand

- It reads as unfinished rather than broken. — stand off the landing and
  look at a jamb:
  `./stand --done --fly --pose -2183,2176,26.84,2178,-110,-14,233.6`
- It reads as a boundary round the place rather than a kerb, and the far
  side reads as unfinished rather than as a hole. — look down into the
  yard over it:
  `./stand --done --fly --pose -2205,2180,26.84,2182,-20,-20,233.6`

## Out of scope

Anything of the mason: no tools, no scaffold, no barrow. A wall with a
workplace laid out round it is a diorama, and what the stacked stone has
to say it says on its own.

Weathering. The ruined hall is drawn with its corners pulled in and its
chips lying against it, and none of that belongs here: this wall is days
old. The two would stop telling two stories the moment they wore the same
geometry.

A gate in the gateway. Spec 0058's already stands there, and the point of
the gap is that the wall round it was never closed.

Anything to stop you walking out of the open end. It is a way out on
purpose.
