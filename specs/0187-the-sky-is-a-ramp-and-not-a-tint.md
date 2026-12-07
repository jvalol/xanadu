# 0187 The sky is a ramp and not a tint

**Status:** implemented
**Date:** 2026-12-07

## Goal

A sunset is gold at the horizon, magenta through the middle and violet
overhead, and the three blend into each other all the way up. Jake, on spec
0186's build, with three photographs: *it's a good starting point but the
colors, hues, saturation all read drab and dreary. colors like this that
dynamically and realistically blend with and shift between each other is
what i want*.

## Behaviour

`sky::sky_at(from_middle, since, eye)` is the sky's own colour at an angle
down from straight up, given as a share of a half turn: nought overhead, a
half at the horizon, one straight down. One function for the day and the
evening, where spec 0099 had a colour and a fixed picture and spec 0186 put
a tint on that picture.

A tint on a fixed picture cannot be a ramp. Spec 0186 could put a red over
the whole dome and spec 0099 a blue, and what a sunset is, is both at once
with the magenta between them.

**The evening is a sum of two beams and not a lerp between two colours.** A
lerp from a gold to a blue passes through neutral, which is the grey Jake
read as drab. Near the horizon you are looking along the long path and what
comes back is the beam itself, `through_the_air` at `HORIZON_IS_FURTHER`.
Overhead the air is thin and what comes back is what thin air scatters out
of a beam that has hardly been through any. Green is the least channel of
both ends, so the sum runs through magenta rather than through grey.

**Ozone is why the top of it is violet and not cyan.** Rayleigh on its own
is 0.23, 0.45, 1.00 of its own brightest, whose second channel is green: a
cyan. The Chappuis band sits across the green and the orange and spares the
blue, so what comes through it has red over green, which is a violet.
`sky::CHAPPUIS` is the shape of that, green eating most and blue hardly,
and `sky::OZONE` how much of it is in the path. Through 1.8 the thin air
comes to 0.099, 0.085, 1.000. It is a shape and not a measurement: the
peak near 600 nanometres and the blue being spared are the parts that set
it, and the depth is a look laddered against Jake's photographs.

**And the horizon has to outshine the zenith**, or the brightest a sunset
can be is the daytime zenith's blue. Each level of the evening keeps `lit`'s
brightest channel, which is what stops the hue deciding how light it is out,
and at the crossing that channel is 0.3255: the gold band came out at 148,
71, 5 and the whole sky read as dreary. `sky::FORWARD` is the lift, 3.2 at
the horizon falling to one overhead, and the reason is real: scattering off
anything bigger than air is thrown forward far more than back, so the sun's
own quarter of the sky returns most of what passes through it. Which quarter
is not something this can say. See *Out of scope*.

**The cloud takes the long beam too.** `sky::cloudlit` reddened off `burnt`,
which is the path from the sun to your own eye, and a deck is not at your
eye: it is two kilometres up and lit round the limb, which is the same path
the air at the horizon is lit by. Off `burnt` the decks came out 1.00, 0.72,
0.32 of themselves, a khaki against a violet sky; `sky::CLOUD_CATCHES` is
1.5, over one because a deck lit along its underside is brighter than the
sky behind it, which is what makes a cloud read as lit rather than as a hole.

### The picture, and the two meshes that wear it

`sky::sky_wash` builds the ramp as a 128 by 128 picture and hands back the
colour it is a share of. A texture is eight bits and cannot hold a colour
past one, so the sky goes in divided by the brightest each channel gets
anywhere in the sky, and the peak is what the dome is handed: the two
multiply back. Channel by channel rather than one divisor for the three, a
sunset's ramp peaking at 0.883, 0.296, 0.372.

It is rebuilt every frame through `Renderer::write_texture`, the engine's
spec 0074, where spec 0099's was uploaded once and left. 16,384 texels off a
256 step ramp, which costs nothing measurable.

**The picture and the mesh it is laid on are one choice, so they are named
in one place.** `sky::backdrop_mesh` is that place and `sky::washed` reads
it. While the choice sat in `main.rs` and the layout sat in `sky.rs` the two
came apart with nothing saying so. Flat, the backdrop is `dome_mesh` and the
picture is a disc seen from below with the apex at its middle. Round, spec
0155 took the backdrop to the engine's own `MeshData::sphere`, whose `v` is
`ring / rings` and so is already the angle down from the top over a half
turn, with `u` going round. The two only ever agreed by being nearly flat:
spec 0186's wash read as a disc on a ball was a pale horizontal streak
nobody could name, and the moment the ramp had a gold end and a violet one
it was an orange sky with a blue disc sitting in the middle of it.

**The bottom row carries the apex and not the nadir.** The one texture
sampler repeats in `v`, so a fragment at `v` nought reads half of the row
above it, which wraps to the last one. On the ball that fragment is the
apex, the sphere's top cap is 4.5 degrees of sky at 40 rings, and half a
sunset's floor mixed into its zenith is a smudge over all of it. The row it
costs is under three degrees off straight down, below the ground and behind
the world.

## Acceptance criteria

- `sky::tests::the_evening_runs_gold_through_magenta_to_violet`: at the
  crossing, red leads at the horizon, blue leads overhead, and green is the
  least channel partway up by a clear margin.
- `sky::tests::ozone_is_what_makes_the_twilight_violet`: Rayleigh alone has
  green over red and through the ozone red is over green, with the plain
  `scatters` asserted as this test's own control.
- `sky::tests::the_horizon_outshines_the_zenith_at_a_sunset`: over twice as
  bright at the horizon as straight up.
- `sky::tests::the_wash_is_read_the_way_the_backdrop_is_laid_out`: every
  vertex of `backdrop_mesh` reads the wash at the angle it actually sits at,
  on the world under test.
- `sky::tests::the_wash_times_its_peak_is_the_sky`: the round trip through
  eight bits is lossless to within a texel, at four hours of the day and
  every row of the picture.
- `tests::the_sunset_is_drawn` on both worlds, spec 0186's picture, reblessed
  here.
- Every daylight reference in the suite moved, the evening bleeding into the
  afternoon through `FORWARD`. `field` and `horizon` were looked at beside
  their old ones and read as the same sky.

## Out of scope

**Which quarter of the sky the sun is in.** `FORWARD` lifts the whole ring
at the horizon, so the gold band is as gold behind you as in front. The
picture has the room for it: both layouts carry an angle round as well as an
angle down, and a texel's own direction dotted with `sun_at` would do it in
one place for both. It is the next thing anybody will notice and it is a
change of its own.

**From space**, still, and still half of what Jake asked for. Spec 0186 says
why: the air's shell is one colour a frame, and reddening a terminator wants
the air shader to do it per fragment off `light_direction`.

**The sun's own disc at the horizon.** It draws white where the sky round it
is gold, spec 0186's lerp to white having been written against a dimmer sky
than this one.
