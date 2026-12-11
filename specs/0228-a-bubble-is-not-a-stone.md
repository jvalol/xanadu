# 0228 — A bubble is not a stone

**Status:** implemented
**Date:** 2026-12-09

## Goal

Make the foam read as froth rather than as a drift of pebbles.

## Why there is anything to fix

Jake, 2026-12-09: *better, but they look like floating stones not bubbles.*

The same complaint has come back in different words four times now:
*cobblestone* on 2026-12-08, *texture on a fluid surface* the same day, and
this. Each round before this one went at the shading.

## Why it was the size and not the shading

A cap of the top layer came out 2.6 cm across in the world, which is a golf
ball. Anything that size lying in a drift is a cobble whatever it is shaded
like, and no amount of work on how one is lit was going to answer that. Foam
off a jet runs a few millimetres. `FOAM_TILE` went from 42 cm to 14, which
takes a painted bubble to 8.8 mm and leaves everything else about the face
alone.

Two rounds were spent on the shading first, and both are worth recording
because each looked right on the face and wrong in the room:

- **A film with a bright rim and a see-through middle.** Correct for a soap
  bubble held up to a window, and it dumps beautifully. In the baths it reads
  as a wet smear: the rim and the glint are a texel or two wide, so the mip
  that is actually sampled at the far side of a tub has averaged both away and
  left only the dark middle.
- **A flat bright body.** Removes the pebble shading, and leaves white coins
  lying on the water, because the roundness came from the shading.

## Behavior

A painted bubble is 8.8 mm. `FACE_GLINT` makes the highlight a bright
pinpoint, which is a wet curved thing rather than a stone of the same shape,
and `FACE_THIN` holds the sheet pale, because what a drift of foam is, before
it is anything else, is white.

`FACE_FLAT` came in here to take the solid's shading off a cap, and spec 0229
put most of it back: at a bubble's size that shading is roundness rather than
cobbles, and it was the size doing the damage all along.

## Acceptance criteria

- a painted bubble is the size a bubble is — `spa::tests::a_painted_bubble_is_the_size_a_bubble_is`
- the painted grain is still bright, and is still grain — `spa::tests::the_painted_grain_is_bright_and_is_grain`
- every bubble on the face is still lit as its own sphere — `spa::tests::every_bubble_on_the_face_is_lit_as_its_own_sphere`
- the water still comes up through the foam that is thin — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`

## Out of scope

- A finer face. `FACE_TEXELS` stays at 256: the tile is smaller, not denser,
  so a texel is 0.55 mm and the smallest layer still paints a bubble three of
  them across.
