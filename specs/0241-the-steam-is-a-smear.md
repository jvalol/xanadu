# 0241 — The steam is a smear

**Status:** implemented
**Date:** 2026-12-10

## Goal

Give the tub steam you can see: a sheet lying on the water that thins as it
rises, drifting through the room, with no shape you can point at.

## Why there is anything to fix

Jake, 2026-12-10: *increase the steam over the tub. not blobs of steam, not
spheroids, thicker near the surface of the water, and wafting through the air
like a smear, as realistic to hottub or the pools of yellowstone steam as
possible.*

Three faults, and they are separate.

It was not there at all. 110 ellipsoids about fifteen centimetres across, at a
fiftieth of alpha each, over a surface eighteen metres wide. Rendered at
Jake's own pose there was not one visible pixel of it. The numbers were
written for a tub that was a tub, and the tub grew to the size of a room.

It had an outline. A solid of constant alpha is a disc: the blend is the same
all the way out to the silhouette and then stops. Spec 0221 made them
ellipsoids and turned them, which answers *spherical* and not *blobs*; no
shape of solid answers it, because the fault is the flat alpha rather than the
shape.

It was thinnest where steam is thickest. The old fade came in over the first
fifth of a life and went out over the rest, so the faintest steam in the room
was the steam on the water.

## Behavior

A puff is one quad wearing a picture, kept square to the eye. `steam_face`
draws four of them: value noise in four octaves, sampled `STEAM_GRAIN` times
flatter across than down, windowed by a falloff that is full only at the very
middle and nothing at all by the quad's own edge. White, because the tint
carries the colour, and unshaded, because steam has no side facing the light.

`Steam` is what one surface's steam is: how many puffs, how wide one is at
birth, how far it climbs, and the most one ever is. The tub and the stove each
say their own, since eighteen metres of water and a metre of iron are not the
same thing. `STEAM_GLOW` is not among them: the light steam has of its own is
a fact about steam.

A puff climbs at `life` to `PUFF_CLIMB`, which is over one, so the column
crowds the water and thins upward with nothing counting it. It is `PUFF_FLAT`
as tall as it is wide when it is born and stands up as it goes, which is the
same picture said in shape: what lies on hot water is a sheet and what leaves
it is a wisp. The tilt grows the same way, so the sheet is level and the wisps
lean. The whole column leans one way at once and the way swings slowly, since
a column that only spreads outwards is a fountain.

Alpha is full by a twentieth of a life and falls off at `PUFF_THINS`, which is
over one, so there is more of it low than high on top of there being more
puffs low than high.

The steam is drawn at `STEAM_OVER`, which is blitzkit's spec 0146: over the
water, over the crust and over the bubbles standing in it. That is the fourth
rung, and the engine's `OVER_ALL` went from three to four to carry it.

It is its own light, per blitzkit's spec 0147, and `STEAM_GLOW` is how much.
Lit by the room alone it comes out the colour of the room, which in the baths
is the colour of the water behind it: at ten times the alpha it is drawn at,
18% of the frame moved and none of it was visible.

**And taking none of the room's light is what makes it affordable.** The
first build asked for the room's and its own together, which cost 7.2 ms of
GPU a frame at Jake's pose and took the baths past the 16.7 a sixtieth of a
second allows. Jake, 2026-12-10, on a clip: *the steam looks good but the
framerate dropped.* It is 0.6 ms now and not one pixel of it moved, the steam
having been saturated all along, so the room's light was adding nothing to it
that could be seen.

## What it measures

At Jake's pose, median GPU over 300 frames, three interleaved runs each: 17.5,
17.0 and 16.0 ms with the steam lit by the room, 10.8, 11.0 and 10.5 with it
its own light, against 10.4, 9.3 and 10.4 for the same frame with no steam in
it at all.

## Out of scope

- A particle system. The engine has none and this does not want one: steam
  over a tub is a lot of soft things going up slowly, and a pure function of
  the clock and the eye says that with nothing to keep and nothing to reset.
- Sorting the puffs against each other. They are one colour, so any order
  blends to the same answer.
- Steam in a mirror. The turn faces the camera, and a frame drawn for a
  mirror has another eye. The baths have no mirror in them.
- The sauna's fug, which is the room filling rather than something rising off
  a surface, and is still `fug` and still ellipsoids.

## Acceptance criteria

- a puff is a smear, lies down on the water, and is square to the eye — `spa::tests::no_puff_is_a_disc`
- its picture has no edge to it and is not lace — `spa::tests::the_face_has_no_edge_to_it`
- the steam rises, gives out, and is thickest where it leaves the water — `spa::tests::the_steam_rises_and_fades`
