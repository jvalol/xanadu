# 0255 — The room casts its own green

**Status:** implemented
**Date:** 2026-12-10

## Goal

Put the green back in the baths.

## Why there is anything to fix

Jake: the blue needs some reconsidering, there used to be more green.

The building hands every indoor room one fill and that fill is blue:
`sky::indoors()` comes out at roughly 0.46, 0.56, 1.0 once it is scaled to
its own brightest channel. A surface takes the hue of the light on it, so
under that fill a neutral surface is royal blue and a teal one is navy.

Turned up to see it, the whole room is blue. The floor is `SPA_TILE`, a
warm grey, and it is royal blue. The ceiling ribs are `SPA_RIB`, a teal,
and they are navy. The only green in the room is where the caustic net
falls, and that green is the texture's own.

So nothing in the room was ever carrying the pool's colour. The tiling in
0252 made that visible rather than causing it: a lit green band over a
navy base is a split you can see, where two navy bands were not.

## Behavior

`spa::POOL_CAST` is what the baths do to the colour of the light in them:
green leads, red and blue fall back, and the three are set so the room is
no brighter than it was.

**A colour and not a dimmer.** How bright this room should be is a
separate question and is still open. Casting the light green at the
brightness it already has is the whole of this change.

## Acceptance criteria

- the baths' own light leads with green, and casting it costs the room no brightness — `spa::tests::the_baths_cast_their_own_green_without_turning_the_lights_up`

## Out of scope

- The room's brightness, which Jake has not been shown a choice on.
- The surfaces' own colours. They are blue because the light is, and
  fixing the light is the smaller change. If the room still wants more
  green after this, `SPA_TILE`, `SPA_WALL` and `SPA_PIER` are the levers.
