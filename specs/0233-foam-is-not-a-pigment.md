# 0233 — Foam is not a pigment

**Status:** implemented
**Date:** 2026-12-09

## Goal

Stop the foam giving off light of its own.

## Why there is anything to fix

Jake sent a close photograph of his own tub on 2026-12-09 with nothing written
on it.

Three things in it were worth measuring against the same render. Two came back
saying the render was already right, which is why they are written here: the
contrast inside the foam, light to dark, is 0.65 of its median in his
photograph and 0.62 in the tub, so the painted bubbles are not flat. The
spread of bubble sizes reads wider in his, but not by enough to be the thing.

The third is not close. In his photograph the foam sits at **0.60** of the
brightness of the open water beside it in the same frame. In the tub it sat at
**1.20** of its own water. His foam is darker than the pool it floats on and
this one was brighter.

Colour is an unclamped multiplier in this engine, so `aim::FOAM` at 1.55 was
foam brighter than white before any light reached it. That is a lamp rather
than a surface, and a lamp lying on water is paint. Foam is water with air in
it, and it is darker than the surface it floats on because it scatters what
that surface was reflecting.

## Behavior

`spa::FOAM_LIT` takes the crust and the bubbles standing on it to half of
`aim::FOAM`, and `SKIN_GLOW` down with it, since the glow is added to the
ambient before the colour multiplies it and leaving it alone puts most of the
brightness back. Measured in the built game at Jake's own pose, the foam now
sits at 0.78 of the water.

**0.78 and not his 0.60.** A sweep reaches 0.58 at a quarter of the old colour
and a `SKIN_GLOW` of 0.18, and it is wrong. His number comes from a daylit pool
whose surface is a mirror; these baths are dim and the water under the crust is
dark, so matching the ratio took the foam down to a grey gravel with the
standing bubbles popping out of it as dots. The ratio was worth measuring and
not worth matching.

**The number lives in `spa` and not in `aim`,** which holds the hue and is
under the voice signature, where changing a colour constant would cost Jake a
reading of the whole file for a number that is not copy. `aim::FOAM` is drawn
by nothing but `spa::skin_tint` and `spa::lump_tint`, so there is still one
place that says how bright the foam is.

## Acceptance criteria

- the foam gives off no light of its own — `spa::tests::the_crust_is_lit_and_barely_lights_itself`

  Softened by spec 0235 and renamed with the claim. This spec asked
  `Instance::glows`, which is any channel past one, and held the crust
  under it. Jake's call of 2026-12-09 put the brightness back to three
  quarters, which is past one, so the test now holds a distance instead:
  a quarter past white is a wet surface and half again past is a lamp.


## Out of scope

- The water's own brightness. The ratio has two ends and this moves one of
  them, because the pool is lit the way the rest of the baths are and the foam
  is not.
