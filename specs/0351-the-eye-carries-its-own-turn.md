# 0351 The eye carries its own turn

**Status:** implemented
**Date:** 2026-12-25

## Goal

The second half of what Jake was feeling in spec 0350: *the mechanics of
flying are odd, like pitch and yaw are somehow wrong*, and *at this height
the rotation still feels unnatural*. The first half was the frame under your
feet. This is the frame behind your eye.

## What was wrong

Where you are looking was two angles, every frame, with the screen's up taken
from the ground rather than from the eye. Yaw turns you about the up where
you stand and pitch tilts you off its horizon, so the two share a pole and
that pole is straight overhead.

Near it the view is nearly along your own up, and there a turn has almost
nothing left to turn: the facing moves a few hundredths of a degree and the
picture spins about the crosshair instead. Flying, which is the only place you
look that far off the level, that is the whole of what a turn does. It is also
why there is a limit at all, one degree short of straight up, since at straight
up the yaw has no answer.

## Behavior

**The eye holds a frame of its own, in your own terms.** Where you look is
that frame's forward and which way up the picture hangs is its up, so the
roll is part of where you are looking rather than a thing read off the
ground. It is held in the terms spec 0350 carries, which is to say it is
carried by the same turn the ground took, so flying a heading over a curved
world holds its pitch as well as its line.

**A look turns the eye in the eye's own axes.** A turn is about the eye's own
up and a tilt about the eye's own right. Looking at the ground from six
hundred metres and turning now swings the view across it, because the eye's up
at that pitch lies along the horizon and the view sweeps sideways about it.

**The picture eases back to level, by how far off the pole you are looking.**
Level is the up the walk would hold where you stand, which down here is the
world's own `Y` by Jake's reading of 2026-11-30 and up on Valhalla's ball is
that ball's. The roll runs back out at `ROLLS_AT`, the same rate the walk's
own up eases at, weighted by the sine of the angle between where you are
looking and that up: looking along the horizon the picture is level and
stays level, and looking at your feet it is left where you put it, because at
the pole level has no meaning and a view that chases one there whips.

**The limit stays, and is cut off the turn before the turn is taken.** You
may still look no further than `FLOWN_PITCH_LIMIT` off the horizon, which is
eighty-nine degrees. A turn is about one line, so the facing runs round a
circle whose axis that line is and there is one angle to cut: the up
projected onto that circle's plane is as near the pole as the facing can get
on it, and the limit is one angle either side of there. Asking afterwards
cannot work, because a pitch read back off a frame is an arc sine and an arc
sine cannot say more than a right angle: gone over the top, the view reads as
one coming back down in front of you, the limit never fires, and two seconds
of the up arrow came out three degrees below the horizon with the picture
upside down.

**And cut against both horizons, since out on the ball they are two.** The
pitch is off the ground under your feet, which is what the plate writes down
and `--pose` stands back up. The picture hangs off the up the walk would
hold. Two kilometres out those are thirty-six degrees apart, and a free eye
travels in the picture's vertical rather than the ground's, so it is the
world's top it would sail over and not your own: cut by the ground's horizon
alone, two seconds of the up arrow came back at fifty-three degrees of pitch
with the picture a hundred and fifty-three degrees round, having never been
within thirty-five degrees of the limit. At the middle of the world the two
horizons are one.

What the limit is for has changed. It used to be the place where a turn
stopped working. It is now the place where the view would go over the top.

**Yaw and pitch are read off the eye rather than the eye off them.** They are
still what the plate prints, what `--pose` takes, what the walk goes by and
what every room's aiming is written in, and while the eye holds a frame they
are written each frame from it. Anything else that sets either of them says
by doing so that the eye's frame is no longer its own: the eye drops it and
the next look starts again from the two angles. A pose, a door, the deck's
pull on the view and a staged walk's steering are all that, and all of them
work as they did.

**Nothing of the walk changes.** The eye holds a frame only while flying, and
a ride is a flight. On the ground the two angles are the whole of it, the
limit is the walker's seventy-four degrees, and the picture hangs off the
ground the way spec 0047 and Jake's choice of 2026-11-30 leave it.

**The roll is the eighth number on the plate**, printed only when it is not
nought, in degrees, and read back by `--pose` as an eighth number that may be
left off. A view with a roll in it could not be written down otherwise, and a
picture Jake can send and not hand back is half a report. `./stand` slices
eight numbers off a pasted line rather than seven, or the roll would be
dropped by the one thing that stands a pose back up.

**And only where the line is eight numbers long.** The log puts the room, the
air, the frame and where the sun stands after the seven, so a line pasted
whole would have read the frame number as a roll and stood the picture forty
degrees round. A longer line gives up its first seven, the way it always
did.

## Acceptance criteria

- A turn while looking at the ground swings the view instead of spinning the
  picture. — `tests::a_turn_at_the_limit_swings_the_view`
- The picture eases back to level after a turn that banked it. —
  `tests::the_picture_comes_back_to_level`
- Looking at your feet, the picture is left where it is rather than chased
  level. — `tests::the_roll_is_left_alone_at_the_pole`
- The pitch still stops at the limit, and the limit is exact. —
  `tests::the_eye_still_stops_at_the_limit`
- A roll is printed and read back, so a rolled view can be handed over, and
  a line with the log's own tail on it carries no roll. —
  `tests::a_rolled_view_is_written_down_and_stood_back_up`
- Anything that sets the angles takes the frame back. —
  `tests::a_pose_takes_the_eye_s_frame_back`
- Walking is unchanged. — `tests::walking_holds_the_ground_s_own_up`

### Verified by hand

- Fly out to the stone, look down, and turn: the ground sweeps under the
  crosshair and comes back level when you level out.

The negative controls, each of which was run:

- Built from the two angles, half a second of turning at the limit swings
  the view 0.9 degrees, where the eye's own frame swings it more than
  twenty.
- With nothing levelling the picture, a turn at forty-five degrees down
  leaves it 33.0 degrees round for good.
- With the levelling unweighted, a second of looking at your feet takes all
  thirty degrees of roll out, which is the whip this is written to avoid.

## Out of scope

**Rolling on purpose.** There is no key that rolls the view, and the roll you
can get is the roll a turn leaves. A barrel roll is a thing to ask for rather
than a thing to find.

**The walk.** Standing on the ground the horizon is the ground's and the
limit is the neck's.
