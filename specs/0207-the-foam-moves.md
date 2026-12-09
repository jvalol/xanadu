# 0207 The foam moves

**Status:** implemented
**Date:** 2026-12-08

## Goal

The crust on the hot tub boils the way a blown one does, and the bubbles
painted on it travel with it.

## Why there is anything to fix

Jake, 2026-12-08, of the tub: *keep going, not there yet. the bubbles look
static.*

They were, twice over, and both of them were things no still picture could
have shown. Every judgement made of this foam up to here was made from a
photograph of it.

**The crust drifted three and a half centimetres a second.** Across a tub
eighteen metres wide that is less than the width of one of its own
channels in the time anybody looks at it. The number was not zero and the
pattern was not frozen, which is why it survived: it was moving, and it
was moving far too slowly to see.

**The painted grain was pinned to the room.** `spa::foam_face` is laid on
the crust by world position, so while the foam slid over the water every
bubble on it stayed exactly where it was. Spec 0205 added the face and
never asked whether it travelled.

## Behavior

**`spa::foam_adrift` says where the pattern has got to**, and is read both
by `spa::foam_at`, which cuts the crust, and by `spa::foam_skin`, which
lays the face on it. One answer, because the grain coming apart from the
crust it is painted on is the fault this spec is about.

**The drift is 0.60 m/s and the churn 1.60.** Measured rather than picked:
at the old pair, five per cent of the tub swaps between foam and water in
a second; at this pair, thirty nine. Churn turned out to matter far less
than drift, which is why only one of them is doing the work.

**The crust is cut eighteen times a second over 140 cells**, where spec
0205 had ten over 180. Moving six times faster, ten a second steps the
crust six centimetres at a time, which an eye following a channel can see.
At 140 and 18 it steps three, and costs 4.8 ms of frame time measured at
the tub with `--cost`: 22.31 ms between frames against a 17.5 ms baseline,
and work 7.38 against 6.52. Twenty a second at 180 cells came to 26.59 and
was not worth it; the fine detail is in the painted face now rather than
in the grid, so the coarser grid costs little.

## Acceptance criteria

- The foam moves, where the drift Jake called static does not — `spa::tests::the_foam_moves_and_its_grain_moves_with_it`
- Its grain moves with it, read off the mesh's own uv, where a grain pinned to the room travels zero — the same test
- It moves rather than being redrawn, so a fiftieth of a second leaves it near where it was — the same test

## Out of scope

**Bubbles that pop.** The painted face is one picture and holds still
within itself: what travels is the whole sheet of it. The thousand six
hundred spheres over it do have lives, forming and going, but the fine
grain does not bubble in place. Doing that properly means more than one
face and a fade between them.

**Water that moves with the foam.** The surface under the crust ripples on
its own and knows nothing of which way the foam is going.
