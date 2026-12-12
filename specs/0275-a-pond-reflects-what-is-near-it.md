# 0275 — A pond reflects what is near it

**Status:** implemented

**Date:** 2026-12-12

## Goal

The field pond buys its reflection only while it is near enough to be worth
one, so that flying over the field does not change speed under you.

## Why there is anything to fix

Jake, with a clip flown west to east across the field: *motion is a little
jerky.* The clip marks 8 seconds of it, from 158 metres west of the pond to
85.

Measured at the seven poses along that line, offscreen, two rounds
interleaved, the frame's work ran **81.4 and 84.4 ms** at the west end and
**30.1 and 30.2** at the east. That is not a stutter, which is a frame that
spikes. It is the cost of a frame changing by a factor of two and a half
over eight seconds, and what that does to motion is the whole of this spec.

`blitzkit::MAX_DELTA_TIME` is 0.05 seconds. A frame longer than that is
handed to `update` as 0.05 anyway, which is engine spec 0002 and is right:
below 20 fps a game slows down rather than taking one step through a wall.
So at 81 ms the world ran at 62 per cent of real time, at 59 ms at 85 per
cent, and at 30 ms at all of it. His hand was steady on `w` and the field
was not.

**What the two and a half was.** One mirror. `pond::gives_back` asked the
frustum whether half the pond's sphere was in view and nothing else, and a
frustum reaches as far as the world does. From 158 metres a pond twelve
metres across was still in it, so the engine was handed a mirror and drew
the whole scene again into its target: sixteen million triangles of tree,
for a pond that is a hundred pixels across. Turning that one pass off took
the same pose from 82 ms to 29, three rounds interleaved.

**The test for it already existed and was passing on nothing.**
`pond::tests::the_water_gives_back_only_what_is_looked_at` has said since
spec 0129 that the pond does not reflect from three hundred metres off. It
passed because `blitzkit::camera::Camera::new` starts with a far plane of
100 metres, which cannot hold a pond at 300 whatever the rule is. The
frustum was answering the question and `gives_back` was not. Out in the
field the real camera's far plane is `field::sees` and the pond was held.

## Behavior

`pond::gives_back` takes where you are looking from, flattened, and asks
how far the pond's middle is before it asks the frustum anything.

`pond::REFLECTS_WITHIN` is 120 metres. Inside it the mirror is pushed and
the water wears `aim::FIELD_OVER_GLASS` over the reflection. Outside it no
mirror is pushed and the water wears `aim::FIELD_WATER`, which is what it
already wore whenever the pond was off screen: the two colours are the same
three channels and differ in their alpha, 0.42 against 0.86.

The threshold is where the reflection stops being legible rather than where
it stops being drawn. Flying over at twenty metres up, against the same
frame with the pass forced on, the reflection is worth 4,932 pixels of
1,137,600 at 70 metres, 1,332 at 100 and 439 at 130. The last of those is a
smudge a hundred pixels wide and twenty deep.

The test's camera is given a far plane of 1,000 metres so that it is
`gives_back` answering and not the frustum.

## Acceptance criteria

- the pond reflects from its own bank and not from behind your head — `pond::tests::the_water_gives_back_only_what_is_looked_at`
- it reflects a metre inside the threshold and not a metre outside it — `pond::tests::the_water_gives_nothing_back_from_across_the_field`

### Verified by hand

The seven poses of Jake's clipped flight, two rounds interleaved, as built
against this: 81.4/84.4 → 29.2/29.3, 74.9/73.6 → 28.0/27.9, 64.3/64.1 →
27.5/27.7, 59.1/58.7 → 27.9/27.9, and then, with the pond inside 120
metres and the mirror still pushed, 44.5/44.7 → 43.7/44.5, 30.5/30.7 →
31.0/30.8, 30.1/30.2 → 30.7/30.9. Every pose on the line is now under
`MAX_DELTA_TIME`.

Rendered from twenty metres up at 70, 100 and 130 metres, with the pass
forced on and with this rule, for the pixel counts above.

## Out of scope

**Why one pass costs 53 ms.** The field's trees are batched into one run
per mesh spanning the whole reach, and engine spec 0069 leaves a run out
whole or not at all, so no extra view can drop any of them. Every mirror
and every lamp's shadow cube redraws all sixteen million triangles. The
lamps pass alone measures 84 ms of GPU out there, and giving the two
shadow-casting lamps no cube at all takes the frame from 82 ms to 76, three
rounds interleaved. Breaking the field into runs by region is what would
make the extra views cheap, and it is a change to how trees are pushed
rather than a threshold.

**The hitch from the mesh pool.** `Renderer::upload_pool` writes every
vertex, index, node and triangle in the building, and it runs whenever a
mesh rebuilt this frame outgrows its range. Measured out in the field it
costs 10.8 ms median and 20.2 worst, and it runs 2.35 times a frame for the
first three seconds of a session and about once every twenty frames after
that. The pool also creeps, 75.7 to 80.3 MB over twenty seconds, and the
process's physical footprint peaked at 17.6 GB. That is the engine's and
its own spec.

**The cap itself.** A frame over `MAX_DELTA_TIME` advances the world less
than real time by design. Substepping the update instead would make the
world keep real time at any frame rate, which is what would stop a slow
frame from ever reading as a speed change. Engine spec 0002 puts a fixed
timestep out of scope and this does not reopen it.
