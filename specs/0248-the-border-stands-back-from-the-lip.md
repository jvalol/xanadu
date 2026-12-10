# 0248 — The border stands back from the lip

**Status:** implemented
**Date:** 2026-12-10

## Goal

Stop the tiled border round the hot tub speckling against the floor it is
laid on.

## Why there is anything to fix

Jake photographed a dashed band running the length of the tub's far rim,
teal and pale alternating in blocks. Moving the camera five centimetres made
it vanish, which is two surfaces in one plane and nothing else.

Spec 0219 had already fixed this border once. It lifted it by
`TUB_BORDER_UP` so its top was no longer in the floor's top plane, and that
was the fault it was shown. Its inner face was still flush with the floor
slab's cut face at the lip: 29 cm of face over 18.84 m, on each of the four
sides.

The top and the inner face are two questions. Fixing the one the picture
showed left the other one to be photographed later, which is what happened.

## Behavior

`TUB_BORDER_BACK` is 6 cm. The border starts that far out from the lip, so
the slab's cut face carries the rim on its own and the border's inner face
is a 12 mm riser standing on the floor well behind it.

## Acceptance criteria

- no border round a bath shares a plane with the floor it is laid on — `spa::tests::no_border_shares_a_plane_with_its_floor`

## Out of scope

- The pool's border, which the test now covers and which already passes.
- `tub_corners` and `tub_corners_band` in `main.rs`, which are read and
  drawn but never assigned, so neither mesh has ever appeared. That is dead
  code rather than a fault in the picture.
