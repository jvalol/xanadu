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

`Hour::sky_at(from_middle, toward)` is the sky's own colour at an angle down
from straight up, given as a share of a half turn: nought overhead, a half
at the horizon, one straight down. One function for the day and the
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
own quarter of the sky returns most of what passes through it.

### The sun's own quarter

Which quarter that is, is `toward`: how much a direction faces the sun, one
straight at it, a half at a quarter turn and nought straight away, taken in
the round so the band fades off above the sun as well as to the sides and
there is no ring left anywhere. `Hour::facing` is the dot and `sky::looking`
is where a texel's own direction comes from.

**One gate, on the whole evening, and not one on the gold alone.** The gold,
the violet and the lift are all things a low sun does to the air you are
looking through, and the air behind you has none of them, so the day sky is
what is behind you and it is going dark. Both were built. The first had the
gate on `along`, the horizon-to-zenith mix, which left the evening fully on
behind you: pure ozone violet at the day sky's own brightness, with half its
red and green, which drew a flat royal blue from the ground to the apex with
no gradient in it at all. The second has it on the day-to-evening lerp, and
the apex keeps half its evening at a crossing, which is the violet overhead,
while the far horizon keeps none.

Having fixed that, the first gate was still in and was tried both ways. It
changed nothing at the sun or behind it, both gates being open at one end
and shut at the other, and across the sun it narrowed the glow from most of
the frame to a patch at its edge: facing a quarter turn off, the two-gate
build drew a flat blue sky over olive ground and the one-gate build drew the
gold spreading in from the side it is on. Neither of the tests here could
tell the two apart, which is why the pictures decide it. The second gate is
out, and `SUN_SIDE` with it.

**The ozone is as deep as you look high**, the twilight light overhead
having grazed the whole limb where the light along the horizon has not. It
is worth 14 levels at its worst over half the frame against a flat depth,
measured from the field at a crossing facing the sun and a quarter turn off
it, for 0.07 ms of a wash: a shade and not a colour, off numbers that are
there anyway.

**And `what_the_air_lends` takes the way you are looking.** The haze is what
joins the ground at the horizon to the sky over it, and with the horizon
gold on one side and a dusk on the other, one colour a frame would have
drawn whichever of them is wrong as a line along the ground. It takes
`forward`, the level look, so the two are asked the same question; the
engine takes one colour a frame, so facing across the band it is the band's
own and the far edges of the frame are a little off it.

### The cloud deck

`Hour::cloudlit(cloud, at)` takes a direction as well, and the deck reads it
off the way you are looking. Ungated it was salmon pink against a dusk blue
with your back to the sun, low cloud and all. High cloud opposite a sunset
really is pink, so the old answer was not simply wrong, but it was the
answer everywhere.

**The way you are looking and not where each cloud stands**, the same choice
as spec 0185's haze and for the same reason: a deck is one mesh with one
tint, so the sun's own quarter cannot be on part of it, and the part anybody
is judging is the part they are facing. Level, off `forward`, so turning the
head up and down does not move it.

**One colour a deck holds the blend up.** The puff lumps of spec 0165 stand
on the deck in the deck's own pass, depth tested with the write off and
nothing sorting them, and what makes that sound is that a deck's lumps all
carry one colour: blended over itself, one colour gives the same answer in
any order. A tint a body was built first and is out. Two of them have to
overlap on the screen to meet at all, and a gold blended over a mauve rather
than a mauve over a gold is still a sunset cloud, so it would not have shown
either; what it would have spent is the one reason the unsorted draw is
sound.

It would also have had nothing to hold it. The lumps are behind `PUFFS` and
off, so every cloud in every frame of this suite is the painted sheet: the
per-body build rendered byte for byte what the per-look build does, and the
lumps painted pure red drew no red anywhere. That is not a reason to leave an
untested path in, it is a reason not to have one.

**Inside a cloud it is asked of no direction at all.** Spec 0182's wash over
the frame when you are flying through a deck has no cloud face in front of
it and the light in there has come from every way at once. `Hour::facing` of
nothing is a half, which is a quarter turn off the sun.

### What it costs

The wash was a ramp of 256 read by radius. A quarter of the sky is an angle
round as well as an angle down, so a ring of texels is no longer all one
colour and there is nothing left to share: every one of the 16,384 is its
own.

Straight through, that was 0.64 ms a frame, in a building that draws one in
10 to 36. `sky::Hour` is what took it to 0.33: `skylit`, `overhead` and
`sun_up_at` are a weather blend, a weather blend and a placement on a ball,
and not one of them is about which way a texel looks, so they are read once
an hour rather than once a texel. `Hour::sky_at` is the sky in a direction
and is the only one there is now, the free call that worked the hour out
every time having become dead the moment the wash and the haze both held an
`Hour`.

Keeping the 16,384 directions in a `OnceLock` was tried and is not in: it
took 0.64 to 0.83 before `Hour` and the trig it saves is not where the time
was.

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
in one place.** `sky::backdrop_mesh` is that place and `sky::looking` reads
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
  vertex of `backdrop_mesh` reads the wash looking the way it actually
  looks, on the world under test, bearing as well as angle down.
- `sky::tests::the_gold_stands_where_the_sun_is`: read off the picture
  itself, the horizon at the sun over three times the horizon away from it,
  with both ends asserted to be the ends.
- `sky::tests::the_wash_times_its_peak_is_the_sky`: the round trip through
  eight bits is lossless to within a texel, at four hours of the day and
  every row of the picture.
- `sky::tests::a_cloud_catches_the_sun_only_where_the_sun_is`: at a crossing,
  a cloud lying at the sun is gold with red over green over blue and over a
  fifth brighter than the same cloud under the day's light alone, and a cloud
  lying away from the sun is that plain cloud to within a thousandth.
- `tests::the_sunset_is_drawn` on both worlds, spec 0186's picture, reblessed
  here.
- `tests::the_sunset_is_off_to_one_side` on both worlds: the same evening a
  quarter turn off the sun, which is the only view in the suite that can tell
  a quarter of the sky from a ring. Facing the sunset, a ring and a quarter
  draw the same frame, which is why every reference here held when the
  quarter went in. Round it holds the cloud's gate as well as the sky's; flat
  it holds the sky's, that pose having no deck in frame.
- Every daylight reference in the suite moved, the evening bleeding into the
  afternoon through `FORWARD`. `field` and `horizon` were looked at beside
  their old ones and read as the same sky.

## Out of scope

**From space**, still, and still half of what Jake asked for. Spec 0186 says
why: the air's shell is one colour a frame, and reddening a terminator wants
the air shader to do it per fragment off `light_direction`.

**The sun's own disc at the horizon.** It draws white where the sky round
it is gold, spec 0186's lerp to white having been written against a dimmer
sky than this one.

That was written of a thing nobody had looked at. Spec 0188 found the disc
was not drawn at all, spec 0140's haze having had the whole of it, and
that the pale disc is the one that reads once it is. The sentence above is
left standing because it is what was believed here and the believing is
the point: a note about how a thing looks, written without a picture of
it, is a guess in the voice of a finding.
