# 0190 The shade was lit by the beam and not the sky

**Status:** implemented
**Date:** 2026-12-07

## Goal

Spec 0189 left the ground on its out-of-scope list and named the wrong
cause for it. It said the field was a mud because spec 0140's haze paints
distant things the colour of the horizon, which is true of the far band and
is a tenth of what is on screen. What made the ground under your feet brown
was the fill.

## Behaviour

The fill is the light in the shade: everything the sun does not reach takes
it whole, and on level ground at a sunset the sun reaches almost nothing,
the beam being along the ground rather than onto it. `filled` turned that
light to the beam's own hue as the sun went down, `burnt`, which is the
deepest orange in the model. At a crossing it came to 0.166, 0.112, 0.042,
and `aim::FIELD_GROUND` being a khaki the grass came out 0.079, 0.052,
0.010. A brown mud under a magenta sky, and a third of the frame at eye
level.

The shade is not lit by the beam. It is lit by the dome, which at that
hour is gold in a band along the horizon and violet over the whole of the
rest of it.

### The whole dome and not a height off it

`Hour::over_the_dome` is that dome, cosine-weighted, which is what a fill
is: every direction of sky times how square on it is to the ground. The
weight peaks at forty-five degrees up and is nothing at the horizon, so
the gold band hardly counts and the violet is most of it. The hue comes out
0.690, 0.330, 1.000 against the beam's 1.000, 0.678, 0.254.

Reading one height off `sky_at` instead would have been a number to argue
about, and the integral is cheaper to defend than to tune.

**The bearing falls out exactly.** `sky_at` is a straight line in `toward`,
so the mean round a ring of sky is that ring's own mean bearing, and the
level part of every direction in a ring cancels: what is left is the sun's
height against the ring's. One loop, down the dome, and no second one round
it.

**Sixteen steps**, because what comes out is a hue and the brightest
channel is handed back untouched. Measured at a crossing against 256 steps,
four steps are out by 0.0157 of a channel, eight by 0.0006 and sixteen by
0.0002, where one level of an eight bit channel is 0.0039.

**Nothing of the brightness is decided there.** `Hour::fills` lerps from
the fill it was handed to that fill's own brightest channel in the dome's
hue, by `turning`. Noon is untouched by construction, which is why only
four references in the suite move.

It costs 287 ns a call, 14 to 301, and the fill is asked 250 times in a
frame of the field: 0.07 ms against a frame of 10 to 36.

## Acceptance criteria

- `sky::tests::the_shade_takes_the_colour_of_the_sky_over_it`, which holds
  the fill at a crossing to `Hour::over_the_dome`'s own hue, asks that
  green is its least channel, and asks that noon is still `aim::FILL`.
  Put `burnt` back in place of the dome and a fill of 0.300, 0.420, 0.700
  comes back as 0.699, 0.474, 0.178, green in the middle, which is the
  beam.
- `sky::tests::the_evening_never_brightens_the_fill`, renamed with the call
  it tests. Multiply `fills`'s far end by 1.2 and it reports a fill of
  0.300, 0.420, 0.700 coming back as 0.293, 0.416, 0.710.
- Four references, the two sunsets on each world. On the round world, which
  is what `./stand` opens, the ground under your feet went 28, 27, 22 to
  24, 18, 47 and the middle distance 36, 30, 22 to 33, 22, 46: a khaki to a
  violet. The far band stays warm, 71, 47, 14 to 67, 39, 30, which is the
  haze taking the horizon's own colour and is right.

## Out of scope

**The flat world's ground barely moves**, 25, 27, 3 to 19, 18, 8, where the
round world's goes violet. The flat world has no geometry to be night with,
so `burns` takes the sun to nothing as it reaches the horizon and the field
is already nearly black there. It is the world `--flat` opens and not the
one anybody plays.

**The beam itself, where it does reach.** A west wall, a trunk or a face at
a sunset should be gold, and on the round world it is, the sun being at
full strength until the ball puts something in the way. Nothing here
touches that: the beam is for what the sun reaches and the fill is for
everywhere it does not.

**The horizon away from the sun, which goes teal**, per spec 0189 and done
in spec 0193, and **the sun's own aureole**, per spec 0188.
