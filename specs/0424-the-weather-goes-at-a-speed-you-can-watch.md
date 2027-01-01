# 0424 The weather goes at a speed you can watch

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake, 2027-01-01, having got his view up off the horizon at last: *the
clouds suddenly start moving really fast.*

## The third wrong unit

Spec 0340 tells the story of the first two. Written as 1.4 metres a
second nothing moved and he read it off a clip: *they don't move, they
just fade into nothing.* Written as spans of the field a day it moved,
and then `--day 600` divided it by thirty and the sky stood still again.

Sixty metres a second is the third, and it is wrong in the same way the
first two were: it is the right number for the wrong place to stand. It
was picked from ground level looking out, where a cloud is kilometres
off and sixty metres a second is a drift. The layer's middle is four
hundred and thirty metres up, so straight overhead the same wind turns
the sky through eight degrees a second. A cloud crosses the whole view
in about eleven seconds. That is not weather, it is a time-lapse.

Nine metres a second is a degree and a bit a second overhead: a sky you
can see moving, and not one streaming past.

It costs the horizon, which goes slow again, and that is the right way
round. You can watch the zenith. Nobody has ever watched the horizon.

## How it is held

The bound this replaces asked that ten seconds carry the weather a third
of one cloud's own width, which is a distance and says nothing about how
fast the sky goes by: what sets that is how far overhead the layer is,
and on a world whose horizon is a hundred metres off, overhead is most
of what there is to look at.

The new one is an angle, and it has two sides, because this number has
now been wrong in both directions.

## Acceptance criteria

- Ten seconds of weather turns the sky overhead through between five and
  twenty five degrees. —
  `sky::tests::the_weather_crosses_the_sky_at_a_speed_you_can_watch`
- And by the same amount whatever the day's length. —
  `sky::tests::the_weather_blows_at_the_same_speed_whatever_the_day`

## And two pictures that are not about the wind

The sun behind a cloud and the moon behind a cloud both pick an hour at
which the field happens to have put a cloud in front. The hour that does
that is a function of how fast the weather is carried, so each of the
three tunings of this number moved the cloud off the disc and left a
picture that blessed clean and showed nothing. This one did: at nine
metres a second the sun stands in open blue sky at the hour the comment
above it says was chosen for cloud.

So the two of them hold the wind they were found at. What they are for
is that a cloud in front of a light hides it, and the world's wind is
free to move again without taking them with it. Their references are
unchanged by this spec.

## Out of scope

How high the layer sits. Four hundred metres is a low base and it is
what makes the angle large for a given wind, but it was chosen for how
the shell reads from inside on a world this small, and moving it moves
the whole sky.
