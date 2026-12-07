# 0194 The ground was one grass times another

**Status:** implemented
**Date:** 2026-12-07

## Goal

Jake, after spec 0193's picture: *now do the ground under a sky with no
sun.* Then, on being shown what the grass reflects: *i thought it was
already a very pale shade.*

He was right about what it says and wrong about what it does, and the gap
between those two is the spec.

## Behaviour

Five degrees under, the field drew **11, 13, 6**: a green-black cut-out
under a deep blue sky with a pink belt in it. The fill at that hour is the
dome's own hue and has been since spec 0190, **0.059, 0.050, 0.157**, which
is blue. The ground did not take it.

A surface cannot give back light it does not reflect. `aim::FIELD_GROUND`
is a pale khaki, 0.47, 0.455, 0.235, and it was drawn multiplied by
`field::turf`, a picture written in two greens whose own light comes to
0.121, 0.172, 0.055. So the ground's reflectance was one grass times
another: **0.057, 0.078, 0.013**, with blue at a sixth of green where each
of the two had it at a half. A chroma multiplied by itself is a chroma
squared.

Measured against the drawn frame, reflectance times fill gives 11, 13, 7
where the renderer drew 11, 13, 6, so there is nothing else in it.

### The picture is a grain and the colour is the colour

`field::turf` now writes greys: `SOIL` and `BLADE`, which are the old pair's
green channel, 110 and 140, carried up together to 173 and 220. The ratio
between them is what it was, which is what
`no_blade_is_brighter_or_darker_than_a_blade_should_be` is written against,
and the grain the picture is has not changed. What has gone is the colour,
which was never the picture's to say.

`aim::FIELD_GROUND` is now the whole of it, 0.23, 0.31, 0.124, and the
ground gives back **0.107, 0.144, 0.057** after the grain's own 0.463. A
third again the light the old pair gave back, four times the blue, and blue
at 0.40 of green, which is about what grass has.

The threshold is not a taste: for the ground to read blue at dusk it needs
`blue / green` over `fill.y / fill.z`, which at five under is 0.32. The old
pair sat at 0.17, half of what it needed. Every number here was picked
against that and then looked at.

**Near and far stay in step by construction.** `land::far_tone` is
`tone * worn` and `land::lets_the_map_through` is one over `worn`, so both
followed the grain without being touched. From seven hundred metres up the
land moved by five levels; from far enough out to see the whole ball,
spec 0191's veil is what you are looking at and nothing moved at all.

### And the sky keeps more of the shade than the sun's height says

`sky::filled`'s share is `sun_up` and nothing else, so it goes on falling at
the same rate through a twilight as it did through an afternoon. The sky it
is standing in has hardly dimmed: measured on a clear evening, the dome is
at 0.41 of noon's five degrees under where that curve hands over 0.33.

`TWILIGHT_LIFTS` doubles it at the hour the sun is level, riding on
`Hour::turning`, which is already the weight of the evening, so there is no
second curve and noon and midnight are untouched. More than those two
numbers differ by, and said plainly as a look: a picture has one exposure
and an eye does not. The hour the sun stops carrying the ground is the hour
a person outside opens up by several stops, and nothing here does that for
them.

`sky::indoors` does not get it. A room's own hour never changes, so there is
nothing for it to open up from.

### What it comes to

Five degrees under, the same field draws **28, 30, 34**: a dim blue-grey
meadow with its tufts in it. By day it is a paler, greyer green than it was,
which is what `FIELD_GROUND`'s own note has said it was all along, a dry
meadow in full sun. Twenty-one references moved and each was looked at.

## Acceptance criteria

- `sky::tests::the_ground_takes_the_colour_of_a_sky_with_no_sun`, which
  holds the ground's own reflectance times the fill at both ends: five
  degrees under it is blue over green and red, at noon it is green over
  both, and the dusk one keeps over half the light noon gives back. Put the
  old khaki and the green picture back and the first arm reports 0.0060,
  0.0069, 0.0036. Set `TWILIGHT_LIFTS` to nought and the last reports 0.35.
- `field::tests::no_blade_is_brighter_or_darker_than_a_blade_should_be`
  reads `SOIL` rather than spelling out the 110 it used to be, and still
  holds the band at both ends.
- `land::coast::the_colour_ramps_across_a_kind` is unchanged in what it
  claims; its control's floor goes 90 to 80, the snapped map now stepping 84
  against the ramp's 32, because a grass nearer the shore and the rock in
  colour has smaller steps to every one of them.
- `garden::tests::noon_is_the_garden_as_it_was` is
  untouched and still passes, `turning` being nought at noon so the lift is
  one there.

## Out of scope

**The flat world has no haze at all.** `sky::haze_a_metre` returns nought
when the world is not round, so a field running to the horizon on the flat
world washes toward nothing and the far ground is the same colour as the
near. At dusk that is most of what aerial perspective is for. The round
world has it and it is thin: ten percent over its own horizon, which on the
arcade's ball is ninety-nine metres.

**The tufts.** `aim::FIELD_TUFT` is still the pair it was and is drawn
through its own blades picture, so it was not part of this. Its note's rule,
that the ground is lighter than a tuft and the tuft lighter than a leaf, is
about colours written down rather than colours drawn, and whether it holds
in what reaches the screen has not been measured.

**Everything else that is drawn through a picture and a colour.** The sand,
the stone, the snow and the sea are each a `tone` times a `grain` the same
way. Their grains come to 0.46 and 0.55 and are near enough grey already,
which is why only the turf showed, but nothing holds them to it.
