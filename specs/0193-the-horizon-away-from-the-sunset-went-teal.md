# 0193 The horizon away from the sunset went teal

**Status:** implemented
**Date:** 2026-12-07

## Goal

Jake: *now do the teal horizon.* Spec 0189 named it and left it: with the
evening gated on bearing, the far horizon was the day's own sky, and the
day's own sky is Rayleigh with green at twice its red.

## Behaviour

`Hour::sky_at` mixed the evening in under a gate of `turning * (1 - along *
(1 - toward))`, which is open at the apex and shut at the horizon away from
the sun. So the one direction the gate shut hardest was the one left
showing the day. Measured at a crossing, looking away: **0.066, 0.142,
0.302**, where blue is only 2.13 times green and green is 2.13 times red.
A middle channel standing alone is what a teal is.

The gate is gone. The evening is now mixed on `turning` alone, so the sky
away from the sun is the same ozone-deepened Rayleigh the rest of the dome
is drawn from rather than a different sky entirely. The same direction now
reads **0.045, 0.059, 0.302**: blue 5.12 times green, green 1.31 times red,
a deep blue.

### What goes in its place

The quarter the sun is not in is not empty in life. It holds two things,
and they are one geometry:

- The air low down opposite the sun is inside the world's own shadow and
  gets no beam at all, so what is left in it is what the lit sky scatters
  down. A dark band on the horizon.
- The air just above that shadow is still in the beam, and the beam
  reaching it has come the whole way round the limb, so what it scatters
  back is the reddest light there is. A pink arch over the dark band, which
  is the Belt of Venus.

`Hour::shadow_at` returns both from one number: `stands`, which is how far
the sun is under, eased over `SHADOW_BY`. The shadow's top is `SHADOW_UP *
stands`, and the same `stands` fades the whole of it in, so the hour the sun
crosses has no step in it. The shadow is a multiply, the belt is added on.

**The belt is a sum and not a blend**, which took three builds. Mixed into
the hue it traded the blue away for the red and drew a mauve band. Lifted as
a share of the whole hue it drew a lighter blue one. In life the belt is a
pink laid over the same deep blue the sky already has, so it is added:
`BELT_BY` times the sky's own brightest channel, which is over one because
the sky it is added to is a twilight sky and the beam is not.

Measured on the clear evening the picture stands in, five degrees under, the
band comes to **0.320, 0.150, 0.271** where the sky over it is 0.040, 0.060,
0.267 and the sun's own horizon at the same minute is 0.667, 0.233, 0.074.
Under half the red of the real one, in a band seven degrees deep.

### `Hour` carries how far the sun is under

`Hour::down` is the sine of the depression and nought while the sun is up,
set beside `turning` from the one call to `sun_up_at` that was already
there. Nothing else in the file had asked how far under the sun was, only
how far from the horizon.

### What this moved in daylight

Taking the bearing gate out changes every direction away from the sun at
every hour, not only at a crossing, because `turning` is small rather than
nought all afternoon. Four daylit references moved by up to 26 levels in one
channel: `field`, `horizon`, `village-common` and `village-well`. The
afternoon sky is a little bluer and a little less milky, the ozone's own
hue reaching round the dome instead of stopping at the sun's quarter. It
was looked at before it was blessed.

## Acceptance criteria

- `sky::tests::the_horizon_away_from_the_sun_is_not_a_day_sky`, which holds
  the away horizon at a crossing as two ratios: blue over three times
  green, and green under one and a half times red. Put the old bearing gate
  back and it reports 0.066, 0.142, 0.302.
- `sky::tests::the_world_s_own_shadow_climbs_as_the_sun_sinks`, which is the
  claim that this is a geometry and not a tint. The belt is 5.0 degrees up
  with the sun two under and 11.0 with it six under; under the belt the air
  keeps `SHADOW_KEEPS` of its light; and with the sun at its highest every
  height on the dome keeps all of it and has no belt on it. Hold
  `SHADOW_UP` at nought and the belt sits at 3.0 degrees at both hours;
  hold `stands` at one and the noon arm reports a shadow in an afternoon
  sky.
- `tests::the_world_s_own_shadow_stands_opposite_the_sunset`, a new picture:
  the same spot as `the_sunset_is_drawn`, five degrees under, looking
  straight away from the sun and level. It is the only frame in the suite of
  a sky the beam has left. The full moon stands in the belt, which is where
  a full moon is.
- `tests::the_sunset_is_off_to_one_side` is blessed again and is the frame
  the goal is about: it ran orange into a drab olive-grey and now runs
  orange through violet into a deep blue.

## Out of scope

**The belt under the round world's veil.** Spec 0191's haze lies along the
low sky on the ball and washes the band: the same frame drawn round has the
belt peaking at 75, 76, 109 where flat it reaches 85, 73, 104, and its arch
sits higher in the frame. It is there and it reads, but the veil is taking
the top off it. Whether the veil should thin against a sky rather than a
ground is its own question.

**The shadow's top past six degrees under.** It stops climbing at
`SHADOW_UP` because by then the band is out of the strip a standing frame
holds. A frame from altitude looking down at the terminator would want it to
keep going, and that is the same work as the sky dome from altitude, which
spec 0189 already has waiting.

**The ground under a sky the beam has left.** The new picture's field is
very nearly black. `sky::filled` takes the dome's own hue, which spec 0190
fixed for a crossing, but there is no floor under it: at five degrees under
the fill has fallen to night's and the grass reads as a silhouette. Nothing
here needs it and the frame is honest, but it is the next thing anybody
standing in that picture would ask about.
