# 0308 Water nobody can see

**Status:** implemented
**Date:** 2026-12-19

## Goal

A body of water's surface is cut again only when somebody can see it.

## Why

Jake asked what a frame costs, and the answer everywhere was about 26
milliseconds of work against a budget of 8.33. Standing in the nook,
which is indoors, has no water in it and draws 3.3 million triangles
for 1.6 ms of card, the frame still read 26.04.

Timing the five phases of a frame put 16.7 of it in `before_frame`,
before anything is drawn, and laps inside that put all of it in one
place:

| what | ms |
| --- | --- |
| the baths' pool | 4.12 |
| the tub and the fountain's thread | 4.6 |
| the foam crust | 3.7 |
| the brook | 1.4 |
| the caustics | 1.1 |
| the pond in the field | 1.1 |
| the garden's pool | 0.63 |
| everything else in `before_frame` | 0.5 |

**The sims are not the cost.** `pool.step`, `tub.step` and the rest run
in `update` and come to 1.7 ms for every body of water in the building.
What cost 16.6 was calling `surface()` or `water_mesh()` and uploading
the result, every frame, for every pool there is, wherever you were
standing.

**And it was already written down.** The sea on the other layer is the
one water with a guard, and the comment beside it is this whole spec:

> rewriting a thousand nodes a frame for water on a layer you are not
> standing on is a bill nobody can see, which is `SEES`'s argument
> again.

Nobody asked it of the other five.

## The thing that decides the whole of it

Two questions, each asked of the thing it is for.

**Out of doors, the frustum.** `in_sight` takes the water's own box and
asks the camera, through engine spec 0151's `holds_aabb`. This is
`the_ball_is_traced`'s reasoning: a cull that disagrees with the
drawing keeps a thing while nobody is looking or drops it while
somebody is, and the drawing's own cull is the one that cannot
disagree. It is tighter than the renderer's, which is by sphere, and
the band between them is water whose box is wholly outside the frustum,
which is water with no part of it on the screen.

**Indoors, the room.** A frustum is a cone and the building is full of
walls: from the nook the cone reaches through three rooms and out into
the field, so asked by frustum alone the gate saved a tenth of a
millisecond of the sixteen. A room's walls are what makes the water in
it unseeable and nothing but the room knows that, so the baths ask
`stood_in` instead, grown by `THROUGH_THE_DOOR` so that standing in the
opening counts.

**And out of doors before either**, which is the game's own answer
rather than a third one. `draw_the_field` already turns on
`sees_outdoors`, and with it false the field is not drawn, so the
water standing in the field is not drawn either. The first build of
this spec left the three outdoor waters on the frustum alone and the
cone went straight through four rooms: from the nook it cut the
garden's pool and the pond out in the field, 1.7 ms a frame for two
sheets of water nobody indoors can see.

**The camera is a frame old**, because this runs before the frame's own
camera exists. What that can cost is a surface you turn to face being
16 ms stale on the frame you meet it, which is a wave that has moved by
less than a millimetre. The sea has been frozen outright for a whole
layer since spec 0133 and nobody has seen that either.

## Behavior

- Standing in the nook: **26.04 ms → 9.02**. The cellar reads 4.71
  and the gallery 5.00.
- On the terrace: **28.17 → 10.80**, with the same 375 draws and the
  same 4,229,964 triangles, so the picture is to the pixel what it was
  and only the waste is gone. Its 95th went 33.1 → 11.13 and its worst
  42.6 → 11.51.
- In the baths, where the water is in front of you, everything is cut
  as before.
- No water's state changes anywhere. Every `step` runs every frame as
  it did; this gates the mesh and nothing else.

## Acceptance criteria

- Water in front of you is cut and water at your back is not. —
  `tests::water_out_of_sight_is_not_cut_again`
- The baths are cut from in the baths and not from a room away. —
  `tests::the_baths_are_cut_from_inside_the_baths`
- And no surface in that run writes itself without asking first, which
  is the one that will still be true after the next pool is added. —
  `tests::every_surface_cut_every_frame_asks_whether_it_is_seen`
- And the three waters out in the field ask whether you are out there,
  which the frustum cannot answer. —
  `tests::the_water_in_the_field_asks_whether_you_are_out_there`

### Verified by hand

- The water still moves where you can see it. — stand at the tub, the
  pond and the brook in turn.

## Out of scope

**What is left.** Measured, and it is drawing. Indoors the frame is
4.7 to 9.0 and most of it is the renderer's own encode: in the nook
`before_frame` is now 0.5, `update` 1.7 and the scene build 1.45,
against 5.2 inside the engine for 506 draws. Out of doors the frame is
about 16 and the scene build is 9 of it, which is the field's cover
within 22 metres of you at 3.6 and the bridge at 2.7. Every one of
those is a thing you are looking at, so they move with the picture and
are a different question from this one.

**An occlusion test.** The engine has the pass and no way to ask it
which mesh survived. With one, both halves of this become the one
question, and the room half could go.

**The garden's pool indoors.** It is gated by frustum like the outdoor
waters, because the garden is open to the sky, and it is 0.63 ms.
