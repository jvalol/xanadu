# 0171 The readout says where the sun is

**Status:** implemented
**Date:** 2026-12-04

## Goal

The diagnostic readout names where the sun and the moon stand, so a frame
about light is a frame that can be argued about without a second render.

## Why there is anything to fix

The pose carries the clock, and the clock does decide where both bodies are,
so nothing here is information the frame did not already hold. It held it the
way a seed holds a world: only by being run.

What that cost is on the record. Jake sent one screenshot of the arcade from
orbit with the note *the shadow of the earth doesn't seem to match where the
sun is*, and answering it meant finding out where the sun was. That took a
render with the sun's drawn direction probed out of the shader, a second with
the ground alone, and a third with the cloud decks off, to establish that the
drawn sun and the lighting sun agreed to a tenth of a degree and the fault was
somewhere else, which it was: spec 0135. Two of those three renders existed
only to recover a number the game knew all along.

Jake, having watched it: *it might help here and for the future to record sun
and moon coordinates as part of the diagnostic data.*

## Behavior

**`Arcade::where_the_sky_is` is the one place it is formatted**, and the three
readouts call it: the plate that N puts on the screen, the line N writes to
the log, and the `--where` line. Three places that say the same thing drift,
per the rule the stair foot and the doorway are named for.

**Directions in the world's own axes.** Where the terminator falls on a ball
is a world-space question, and your own up turns under you on a round world
while these two do not. A sun given in the camera's frame would change as you
looked away from it, which is the opposite of a fixed thing to compare a
picture against.

**`up` is the exception and is local on purpose.** `sky::sun_up_at` is the
sun's height over the horizon *you* have, your own height's dip included, per
spec 0136, and it is what `sky::sunlit` and `sky::filled` key the whole day
off. The number that decides the fill is the number worth printing.

**The sun it names is the sun the scene is lit by.** `sky::sun_at` is
`sky::sunlight` negated, one function away from the vector the shader is
handed, and the test holds that the two sum to nothing. A readout computed its
own way from the hour would be a second angle that can disagree with the
light, and a readout that can disagree with the light is worse than none.

**It goes after `seeing` in the log and on a line of its own on the plate.**
`read_pose` takes the first seven numbers and `./stand` cuts the line at the
word `seeing`, so a pasted N line still stands up a frame and carries nothing
extra into `--pose`.

## Acceptance criteria

- Each of the seven numbers the readout names is the one the sky modules give
  for that clock, and the sun it names and the sun the scene is lit by are one
  vector. — `tests::n_says_where_the_sun_and_moon_are`
- The readout changes with the hour, which is the control: a line of the right
  shape with a constant in it would pass the first half for ever. — the same
  test's second half

### Verified by hand

- Press N anywhere and read the third line of the plate.

## Out of scope

**The moon's height.** `moon::showing` is a fade and not an angle, and the
question a moon picture actually raises is its phase, which is the angle
between the two directions already printed.

**How far away either one is.** `moon::off` varies over the month and nothing
about a shadow or a terminator depends on it.

**The weather.** Which decks are drawn and how thick the air is are the other
half of what a sky looks like, and `--sky` and `--clouds` already say the
first of those on the command line that set it.

**Anything readable back.** This is seven numbers to look at, not an eighth
through fourteenth field of the pose. A frame of the sky is already restored
by the clock.
