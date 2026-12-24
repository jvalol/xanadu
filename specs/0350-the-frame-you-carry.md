# 0350 The frame you carry

**Status:** implemented
**Date:** 2026-12-24

## Goal

Jake, twice, off two recordings: *the mechanics of flying are odd, like pitch
and yaw are somehow wrong*, and then *at this height the rotation still feels
unnatural*. This is the first of the two things under that.

## What was wrong

The turn out of your own terms into the world's was worked out fresh every
frame, as the shortest turn from the world's Y to the up where you stand.
That is a grid with its pole at the arcade. Lines of it run out from the
building and round it, so a heading held is a heading that bends: out along a
radius the grid agrees with you and nothing is visible, and across it you
curve.

Measured in play, from two kilometres out and four hundred metres up, holding
one heading for a minute:

| heading | off its own line after a minute |
| --- | --- |
| out from the building | 0.004 degrees |
| across it | 35 degrees |

Held long enough, the across flight converges on the point opposite the
building and sticks there, 9,999 metres into a half lap of 10,000, which is
the pole of that grid and where it has no answer at all.

## Behavior

**The frame is carried with you, turned by the turn the ground took.** Each
step, the frame is turned by the shortest turn from the up it had to the up
under your feet now, and nothing else. That is the same turn the ground
itself made, so a heading means the heading you had.

**Nothing is carried until a step carries it.** A pose, a door and a test
standing the camera in a room all leave the frame unset, and an unset frame is
the one that place is owed. The frame handed out is brought into line with the
ground before it is given, since a frame whose up is not the up under your
feet is a world drawn on its side, which is what forty-six pictures came back
as the first time this was written.

**A jump is worked out fresh.** Two degrees of up in one step is eight hundred
metres of this world, where the fastest thing anybody does is 400 metres a
second, which is seven metres a frame. Anything past that is a door, the
glass, the tesseract or a pose, and those are not steps: the frame there is
worked out from where you now are, the way everything was worked out before
this spec, so a heading written down for a place still means there what it
says.

## Acceptance criteria

- A heading held while flying stays on the line it started on, across the
  world as well as out along it. —
  `tests::a_heading_held_while_flying_stays_on_its_own_line`
- A jump works the frame out fresh rather than carrying it. —
  `tests::a_jump_works_the_frame_out_fresh`

### Verified by hand

- The negative control: with the frame worked out from where you are, the
  first test fails at 36.0 degrees, which is the 35 Jake flew.
- Fifteen references moved and were blessed. Nothing in them is different to
  look at: the sky over the zenith has the same sun in the same place and the
  same bank of cloud, and what counts as 26 per cent of that frame is the
  speckle at the cloud's edge landing on the other side of a channel. Once the
  body has settled against the ground, the frame it carries is a hundred
  thousandth of a degree of roll away from the frame that place would be
  given, and these pictures are held to the pixel. A ten millionth of a radian
  written into the old code, which is a change nobody could see, moves 14 per
  cent of the zenith and 14 of the pond.

## Out of scope

**The other half of what he is feeling.** At the pitch limit the view is
nearly along your up, and a turn there spins the picture about the crosshair
instead of swinging it: yaw and pitch share a pole of their own, and the
screen's up is the ground's up, which is what forces the limit. Fixing that
means the eye carrying its own turn rather than being built from two angles,
which is a change to the readout, the poses and the plate. It is a question
for Jake rather than a thing to do quietly.
