# 0385 A fitting is a shade and its glass

**Status:** implemented
**Date:** 2026-12-30

## Goal

A lamp in this building should look like a lamp. Every one of them was a flat
white box.

## Behavior

`aim::fitting` multiplies a lamp's colour by `GLOWS_FROM + lit * GLOWS_BY`,
which is 1.15 and 1.05, and the answer is what the whole shade is drawn in.
For the lamp over the billiards table that is (1.0, 0.93, 0.78) times 1.99,
or (1.99, 1.85, 1.55). Every channel is past one, so all three clamp to one
together and the box is drawn in flat white: no warmth, and no shading
between its faces, since they are all equally past the top. The gallery's
pendant is (2.67, 2.49, 2.09) and even the dimmest fitting in the building,
the mirrors' at 0.35 lit, is (1.52, 1.52, 1.52). There is no bloom, glare or
tonemap pass in the engine, so there is nothing downstream to turn that back
into a shape.

Spec 0097 is not wrong about this. A channel past one on an eight bit canvas
is the whole of what a glow is, and that is how a lamp says it is a lamp
rather than a pale box near one. What it cannot do is be the whole fitting.

So a fitting is two things now. `Plain::push_shade` draws the body as an
ordinary lit surface in `aim::SHADE_BODY` and hangs a second, smaller box
under it which carries the glow. The body takes the room's light like any
other surface and so has a top, a side and an underside that read
differently. Only the glass is past one.

`aim::glass_of` says where that second box goes, in proportions rather than
lengths, because these shades run from the sconce's 9 cm to the table lamp's
50 and a clearance that suits one disappears in the other. The glass is
`GLASS_OF_A_SHADE` of the shade's own depth and `GLASS_INSIDE` of its
footprint, and it sits a fifth of its own depth up inside the body. Its top
is therefore buried and its bottom hangs proud, so no pair of faces is
coplanar: two faces in one plane fight, and this building has met that eight
times.

All six fittings go through it: the table lamp, the wall sconces, the two
kinds of pendant, the sign's lamp and the gallery's.

`SHADE_BODY` is the same green as `CLOTH` today and is its own number. The
baize is what you play on and this is what the room's lamps hang in. They
are two questions with the same answer, and the test is whether they would
still agree if one of them changed.

## Acceptance criteria

- Every shade in the building hangs its glass below its own underside, with
  the top of the glass buried in the body. — `aim::tests::a_shades_glass_hangs_under_it_and_not_in_its_face`
- No shade's glass is as wide or as deep as the shade, so the rim stands
  round it on all four sides and no two sides are coplanar. — `aim::tests::no_shades_glass_is_as_wide_as_the_shade`
- No lamp colour is pushed without a shade over it. — `aim::tests::every_lamp_in_the_building_is_drawn_as_a_shade`
- A brighter lamp still gives a brighter fitting, which is what spec 0097
  promised and what a flat cap on the colour would have broken. — `aim::tests::a_fitting_glows_by_the_lamp_it_holds`

### Verified by hand

- The lamp over the billiards table reads as a shade with a lit edge rather
  than a white slab, and from the end of the room no longer merges with the
  doorway behind it. — `--fly --god --pose "-20.8 -3.0 -8.2 1.55 180.0 1.0 0.4" --record`
- The nook's and the gallery's pendants read the same way. — `--fly --god --go nook --record` and `--go gallery`

## Out of scope

**Capping the brightness.** The first idea was to scale a fitting's colour
so its brightest channel lands near 1.3, which keeps the ratio and so keeps
the warmth. It is refused by this repo, and rightly:
`a_fitting_glows_by_the_lamp_it_holds` fails on every cap tried, because
once two lamps are both over the cap they land on the same value and the
gallery's 1.45 stops being brighter than the mirrors' 0.35.

**Deepening the colour before brightening it.** Raising each channel to a
power keeps the ordering and drops the dim channel under the clamp, so a
warm lamp stays warm and a bright one stays white. It renders well and it is
a smaller change than this one. It was not taken because it buys colour and
not form: the big face of a shade is still one flat tone, since it is past
one everywhere however far the colour is deepened. If the glow ever wants
tinting, that is the lever.

**The light itself.** Lamps, ranges and colours are untouched. Only what is
drawn has changed, so no room is any brighter or darker than it was.

**Round shades.** `cellar::turned` is right there and a shade off a wheel
would read better than a box. These are still boxes.
