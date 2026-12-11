# 0261 — The crust keeps up

**Status:** implemented
**Date:** 2026-12-11

## Goal

Stop the hot tub's foam stepping.

## Why there is anything to fix

Jake, 2026-12-11, on a clip taken standing in the tub: *the steam is
smooth but the bubbles move jerkily.*

Filmed a second at his own position and measured frame against frame, the
foam changed by 1.2 levels a pixel on three frames in four and by 22 on
the fourth. The steam over it ran a steady 1.8 every frame. A surface that
moves once in four frames inside a picture of sixty is a surface that
steps, and 0254 is where the four was written.

Freezing each clock in turn says which one it is. With the lumps held
still the spike is 22.3 where it was 22.4. With the crust held still it is
gone, and the foam runs a flat 1.1 to 3.0. So the thing stepping is the
sheet, and the bubbles standing on it only ride.

The four was a cost. Timed on this machine, the cut ran 3.5 ms on one
thread and the lumps 2.5 beside it, which is the 6.28 ms 0251 measured
and the reason nothing cuts twice in a frame.

## Behavior

The cut is split over threads, the way `foam_face` already paints, and
then given twice the frames.

Timed in its parts the cut was 1.70 ms reading the field, 0.04 ms turning
that into corners, 0.96 ms walking the triangles and 0.8 ms giving each
band its own corners. The first and the last of those are split: the
field in rows across `crews()` threads, the bands one thread each, since
there are four of them and they share nothing but the sheet's corners,
which are only read. That takes the cut from 3.5 ms to 1.9.

`crews()` is named rather than worked out twice, because `foam_face` was
already asking the same question.

The water's height comes from the caller and is now read from every
thread at once, so `foam_skin` asks for `Fn(f32, f32) -> f32 + Sync`.
Nothing passed one holds a lock or a cell.

`CUT_EVERY` goes from `[4, 4, 6, 6]` to `[2, 6, 6, 6]` and `CUT_ON` from
`[0, 2, 1, 3]` to `[0, 5, 1, 3]`. The crust takes every even frame, at
thirty a second. The three left share the odd ones at ten each. **Spec
0262 moved both again**, to `[1, 4, 6, 6]` and `[0, 0, 1, 3]`; what
survives from here is the threading.



**What pays for it is the lumps.** There is one cut a frame and the crust
now takes half of them, so the other three fit in the odd half. Giving
the lumps a period of four would hold them at fifteen and push the face
and the caustic to seven and a half, and the face is the grain whose
bubbles swell. Of the three, the lumps are the one whose freezing could
not be measured against the crust at all, so they take the cut.

The worst frame is cheaper than it was: 1.9 ms where it was 3.5.

## What this does not finish

**Answered the same day, by spec 0262.** Jake read what follows and said
to do the sixty. The crust is out of the rotation now and the rates the
other three had before this spec are back.

Filmed again, the foam's change per frame runs 17.5, 2.5, 17.5, 2.5: the
step is half as frequent and smaller, not gone. Cutting every frame was
filmed too, as a probe and not as a change, and it runs a flat 12.1 to
13.0 with a ratio of 1.1, which is what smooth looks like. That wants the
crust out of the one-cut-a-frame rotation, and the rotation is 0251 and
0254's, so it is Jake's call rather than a tidy-up. At 1.9 ms beside the
lumps' 2.5 the worst frame would be 4.4, which is still under the 6.28
that rule was written against.

## Acceptance criteria

- the threads between them read every node of the grid exactly once — `spa::tests::every_node_of_the_crust_is_read_once`
- every clock's gaps are still its own period, with nothing falling behind — `spa::tests::the_baths_cut_on_a_clock_and_nothing_falls_behind`

## Out of scope

- The baths' colour, which is still open on `aim::SPA_GLOW`.
