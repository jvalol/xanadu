# 0186 The sun goes the long way through the air

**Status:** implemented
**Date:** 2026-12-07

## Goal

The day ends in a sunset and begins in a sunrise, on the sky, on the cloud,
on the ground and on everything the light falls on, rather than the sun's own
colour going warm against a noon-blue sky.

## Behaviour

Three calls, one of which is the whole of the reason.

`sky::burnt(up)` is what a channel of sunlight has left after the long way
through the air, one at noon by construction and reddest at the horizon.
Which channel goes first is Rayleigh's and none of mine: scattering runs as
the inverse fourth power of the wavelength, so against green the red is
attenuated 0.51 as hard and the blue 2.23 times as hard. `sky::WAVELENGTHS`
names the three colours a channel stands for, 650, 550 and 450 nanometres,
and the exponents fall out of them.

`sky::sunset(up)` is how much of a sunset is on, and it cannot be derived.
Real air mass is near one until the sun is a few degrees up and then climbs
away, which on a twenty second day is a third of a second of colour and a
flicker. So the width is chosen to be watched: `(1 - up)` cubed, which is the
shape the hand-tuned term in `sky::sunlit` already had. It takes `up` by its
size, so it is a hump on the horizon and not a floor under it, full at the
crossing and nought at noon and at midnight. A term that held through the
night would paint the whole night red, the night sky having no sunlight
through it to redden, and the same hump comes up twice a day, which is what
makes a sunrise.

`sky::BURNS_BY` is what the green channel has left at the crossing, and is
the one number to turn.

**A beam takes it as a multiply and a sky takes it as a hue.** The sun's own
light, `sky::sunlit`, and the drawn disc, `sky::sunlit_disc`, are multiplied
by `burnt`: they are the thing seen through all that air, so they redden and
dim together, and `sunlit` loses the two hand numbers that said so before.
They were close. They took 0.30 off `aim::SUN`'s green and 0.42 off its blue
at the horizon and nothing off its red, which is an optical depth ratio of 2.100 where the
fourth power says 2.2345. What they could not do is reach the sky.

**And the disc gives up its headroom as it goes down.** `aim::SUN_DISC` is
11, 9.4, 7.4 against a screen's 1, which is how a thing too bright to look
at is written here. Reddened at the crossing it is 7.3, 4.2, 1.25, so all
three still clip and the first build drew a white sun on an orange sky. A
sun on the horizon is a sun you can look at, so the exaggeration closes with
the same curve that reddens it, and what is left is the colour.

A sky cannot take the multiply, and this is the one thing here chosen against
its reason. Extinction only ever takes away, so `burnt` multiplied into a
blue sky gives a grey one: the measured dome at the horizon went 86, 124, 178
to 81, 106, 125, which is the blue coming out and nothing going in. What
makes a real sky orange is not its own blue surviving but the long-path beam
scattering *into* your eye, and that is an addition this file has no geometry
for. So `sky::reddened` keeps the brightness the sky had and swaps its hue
for the beam's, which is where that addition would have put it. It never
brightens; between the two ends the red is still climbing while the blue has
gone, and the peak dips to 0.73 of what it was.

**On every finished sky colour.** `sky::what_the_air_lends`, which spec 0185
made the one call the dome, the air's shell and the haze all read;
`sky::cloudlit`, which is the cloud's own tint and is new here because four
places were each spelling out `skylit` times a tint and each would have
grown a `reddened` of its own, those being the flat world's deck, a round
world's decks, the lumps standing on them and spec 0182's wash over the
frame; and `sky::filled`, which is the sky seen as a fill, so the shade
under a tree is the evening's and not noon's. `filled` being the same call
`gives_off` divides out and the engine multiplies back keeps those two in
step without a word said at either.

Two builds got the placement wrong before this one, and both are worth
keeping written down. On the dome alone it drew a warm sky with navy cloud
across it, the clear sky at 118, 110, 89 and the cloud at 72, 80, 104, which
is a frame nothing in the world makes. Inside `sky::skylit` instead, so that
every caller got it for free, it is wrong by one multiply: each of those
callers goes on to multiply by a weather's own tint, and a warm sky times
that blue is a green one. The dome came back at 0.094, 0.121, 0.080, with
green the largest channel.

A lightning flash is added after `reddened` rather than passed through it.
Lightning is its own light and has not been the long way through anything.

## Acceptance criteria

- The sunset is full at both horizon crossings and nought at noon and at
  midnight, and a day has exactly two of them. — `sky::tests::the_sunset_comes_up_twice_a_day`
- Red, green and blue come out of the low sun in the inverse fourth power of
  their wavelengths, and the sun overhead is handed back whole. — `sky::tests::the_blue_goes_out_of_the_low_sun_first`
- The evening never brightens a fill, and never takes it below 0.6 of what
  it had. — `sky::tests::the_evening_never_brightens_the_fill`
- At a crossing the shade is the colour of the dome over it, and with the sun
  at its highest it is handed back untouched. — `sky::tests::the_shade_takes_the_colour_of_the_sky_over_it`

  Both of those read `reddened` when this was written, and said *sky* for
  what it answered. Spec 0187 took the dome off it and spec 0190 the beam's
  hue, and what is left of it is `Hour::fills`, which colours the shade and
  nothing else. The claims are this spec's still: the lerp never brightens
  and noon never moves.
- The sky is never black, at any hour, which is the floor `BURNS_BY` is held
  by. — `garden::tests::the_sky_is_never_black`
- Noon is the garden as it was, which is what holds `sunlit` through the term
  it lost. — `garden::tests::noon_is_the_garden_as_it_was`
- A sunset over the field is drawn, on both worlds. — `tests::the_sunset_is_drawn`

### Verified by hand

- Whether a sunset is the right depth, which is `BURNS_BY` and Jake's. Three
  rungs at 0.70, 0.45 and 0.25, everything else held, standing in the field
  west of the arcade with the sun on the horizon:

  cargo run --release -- --fly --pose -300,2,15.15,1.55,257.5,-1,255 --day 2000

  `tests::the_sunset_is_drawn` holds a frame of the same thing as a
  picture, out of doors on both worlds, so what is left here is the taste.

## Out of scope

**The sun's own quarter of the sky.** A real sunset is a band near the sun
and a blue zenith behind you. The dome carries one colour and no direction,
`Scene::backdrop` taking a colour and a picture, so a tint here is the whole
sky at once. Giving the dome a direction is an engine change and its own
spec.

**From space.** Jake asked for all of this to be visible from orbit as well
as from the ground, and this is not. The air's shell is one colour a frame,
and `sun_up_at` is the sun over your *own* horizon: from 8,000 metres over
the default ball the eye's horizon is already 73.5 degrees down, so `sunset`
is near nought while the sun is anywhere above it. Rendered at three hours
from there, the planet is blue at all three. A terminator that reddens wants
the air shader to redden per fragment off `uniforms.light_direction`, which
it already has.

**The moon.** A low moon reddens for the same reason and does not here.
`sky::reddened` takes the *sun's* height, which is the wrong angle for a
body that sets at its own hour, and `moon::lit` would want `burnt` of its
own. It lands on its own colour as it did: the moon goes through
`gives_off`, which divides the reddened fill out and the engine multiplies
it back.

**The hour of the crossing is the eye's.** It follows from spec 0136 and is
only surprising in a staged picture: standing, the sun sets near 0.5 of a
day, and from 25 metres up it sets at 0.54.
