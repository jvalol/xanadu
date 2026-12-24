# 0348 The bolt itself

**Status:** implemented
**Date:** 2026-12-24

## Goal

Jake: *we have lightning, kind of, and thunder. but no storm clouds or bolts
of lightning.* Spec 0347 did the cloud. This is the bolt.

## Why there is anything to fix

Spec 0016 lights the whole cloud from inside when a strike lands, and defends
doing that rather than drawing anything: ninety-nine strikes in a hundred are
a flash behind cloud, the cloud's own shape is a better picture of the light
than a patch would be, and a patch drawn with a texture's alpha comes out as
a disc with a rim, because alpha in this engine is a stencil rather than a
blend.

All of that stands and none of it is about a mesh. A channel that glows is
geometry, which has no alpha to be a stencil of.

## Behavior

**A forked channel, from the cloud's floor to the ground.** Fourteen pieces
down the main channel, which is where the kinks come from: at six it is a
bent stick and past twenty the steps are shorter than the channel is wide and
it straightens out again. Three forks leave it partway down and end in the
air.

**Worked out from the strike's own number**, the way the strike is. Eight
channels are kept and a strike takes the one its number lands on, because a
mesh is uploaded once and a storm strikes every eleven seconds.

**It wanders and still lands where it struck.** The wander is a walk that is
straightened at both ends, so the top is under the cloud it came out of and
the foot is on the spot the thunder is timed from.

**It stands where you were when it flashed.** A strike's distance is how far
it was from whoever saw it, so the channel is put at that distance from that
spot and stays there for the half second it burns, rather than sliding along
beside you as you walk.

**Turned into the flat frame and back.** Where you are is a point on a
sphere whose middle is a radius under the arcade; a bearing and a distance
are the flat world's terms. Added straight to where you are, the bolt is
right by the arcade and a kilometre underground three kilometres out.

**Solid while a stroke burns, and gone between them.** A channel drawn faded
is a translucent thing, and a translucent thing here writes no depth: the
cloud march behind it walks on to the ground and lays a whole storm over the
top, which puts the bolt out. Drawn solid it writes depth and the march stops
at it. What that costs is nothing, because `sky::flashing` is three strokes a
twentieth of a second apart and falls to about a fifth of itself between them.
The channel goes out and comes back twice. The flicker is the bolt.

**Nothing decides which strikes you are shown.** The bolt is put where it
struck and the ground in front of it hides it. This world's lap is twenty
kilometres, so the ground falls away a metre every fourteen: a strike at the
far end of `sky::FAR` stands a kilometre below your feet and is never seen,
one at 500 metres shows all but its foot from thirty metres up, and from the
garden at eye height the horizon is a hundred metres off and almost every
bolt is under it. Flying is where the storm is worth watching, which is where
Jake was when he asked.

## Acceptance criteria

- The channel runs from the cloud's floor to the ground, and down the whole
  way. — `bolt::tests::a_channel_runs_from_the_cloud_to_the_ground`
- It wanders on the way, within a bound. —
  `bolt::tests::the_channel_wanders_without_wandering_off`
- The forks leave it partway down and end in the air. —
  `bolt::tests::the_forks_leave_it_and_end_in_the_air`
- One seed is one bolt, and two seeds are two. — `bolt::tests::a_seed_is_a_bolt`
- It stands at the strike's own bearing and distance from where you were. —
  `bolt::tests::the_bolt_stands_where_the_strike_did`
- It stands on the ground wherever on the ball you are, rather than under
  it. — `bolt::tests::the_bolt_stands_on_the_ground_wherever_you_are`
- It is drawn solid while a stroke burns and not at all between them. —
  `bolt::tests::the_channel_burns_in_strokes`
- And the flash's own strokes cross that line more than once, so the flicker
  happens. — `bolt::tests::the_flash_crosses_that_line_more_than_once`
- It has a width from any side and faces both ways. —
  `bolt::tests::the_bolt_is_drawn_from_any_side`
- A bolt is drawn where a strike landed. — `tests::a_bolt_is_drawn`

### Verified by hand

- The second strike of the storm from thirty metres up, 510 metres off:
  `./stand --at 0.25 --day 3600 --sky storm --fly --pose
  "-7.81,30.0,60.84,30.0,147.4,4,0" --record /tmp/bolt.play`, which flashes
  at 30.4 seconds in.

## Out of scope

Cloud-to-cloud flashes for the strikes that stand below the horizon, which is
most of them. The storm's light on the ground, which is still a fair day's.
