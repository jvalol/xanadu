# 0175 The camera looks where the moon is seen

**Status:** implemented
**Date:** 2026-12-05

## Goal

Anything that aims at the moon aims along the line from the eye to it, not
along the line from the middle of the world.

## Why there is anything to fix

Spec 0138 gave the moon a ring and a place on it, and `moon::seen_from` with
it: the real direction, from where you are standing. The drawing has used
that ever since. Four other readers did not.

On the flat world the two are one answer, a world with no middle having no
parallax to have. On the ball the moon rides at `moon::orbit()`, which is
2.4 radii, and the eye stands a whole radius off the middle, so the lines
part by as much as the planet's own angular radius from the ring. Measured
from the garden's way out, 24.8 degrees at every hour of the day.

What that drew: the clip's one look at the moon turned to a point 25 degrees
over a moon sitting within a degree of the horizon, and the frame published
a dark wall. The `--where` line printed the same wrong direction, so a
reading taken to check the aim confirmed it.

## Behavior

**`moon::seen_from` is what aims anything.** The clip's moon look, the two
staged pictures of it, and the sun-and-moon readout all take it. `moon::at`
stays, being the ring's own direction and what `stands_at` and the phase
work is built on, and says in its own doc that it is not the one to point a
camera with.

**Nothing moves on the flat world.** `seen_from` returns `at` there, so the
published clip, both moon references and the readout are byte for byte what
they were.

**And the two tests of the clip's moon now ask about the moon.**
`the_clip_looks_at_the_moon` compares the look against `seen_from`, which is
the thing that will be on the screen.

## Acceptance criteria

- The clip's last look from the garden's way out is the direction the moon
  is seen in from that eye. — `tour::tests::the_clip_looks_at_the_moon`
- The readout's moon is the direction it is seen in from the camera. —
  `tests::n_says_where_the_sun_and_moon_are`

### Verified by hand

- `--film=clip --done --flat --picture-for 17.5` is unchanged: the moon
  centred over the village with Bifrost to the left.

## Out of scope

**Whether the globe's clip has a moon shot at all.** It does not, and this
is not what stops it. With the aim right, the moon from that stand is west
of x = -0.5 only below 11 degrees of altitude, and the garden's own west
wall stands four metres away and four metres high, so every western hour is
behind it. The hours that are clear, 0.75 to 0.83, put the moon 68 to 110
degrees from Bifrost, which is a different quarter of the sky and a
different shot. `tour::tests::every_look_in_the_clip_has_something_to_look_at`
and `the_clip_looks_at_the_moon` both fail on the ball and are left failing,
the frame being Jake's to compose.

**The moon's lean.** Asked for, and measured against spec 0138's own test
rather than argued: every value from -0.78 to -0.9 clears the planet's
shadow and gives no hour at all at which the moon is lit, west and clear of
the garden; -0.5 gives one, at 35 degrees up, and puts the moon back in the
planet's shadow. The lean that keeps it out of the shadow is the lean that
keeps it out of the west.
