# 0274 — The wall fences the garden

**Status:** implemented

**Date:** 2026-12-11

## Goal

The only wall along the field's edge is the garden's own, and it is drawn.

## Why there is anything to fix

Jake, from a hundred metres up: *I don't know what the wall or the path
that leads from the right, down, and up to the left are about. why are
they there?* The path is `base`, the rock the building stands on, and it
is spec 0136's and stays. The wall is `field::wall`.

That wall ran the length of the ground slab, which follows you, so it was
three hundred and twenty metres of fence either side of a garden sixteen
metres long. It crossed his frame corner to corner. Spec 0271 already had
it down as fault one, for cutting the arcade's own stone apron off from
the field.

Its length was load-bearing when it went in. The field was a half plane:
walk out of the gap, round the garden's corner and east, and there was no
ground. Jake did, in seconds, and came back standing on the hall's
ceiling.

**That stopped being true at spec 0136.** The ground you stand on out
there is `field::patch_at` now, a patch carried with you, and it has no
edge to walk off. Walked east from the field for twenty seconds at
thirteen places from two hundred metres south to two hundred and forty
north, with the wall taken out, nothing fell anywhere: every body either
stopped against the building or walked out onto ordinary land. The fence
had been holding up nothing for a fortnight.

**And over the garden's own stretch it drew nothing at all.** The fence's
solid pieces began past each end of the garden, because the garden walls
its own span, and its drawn runs did the same. The garden's west wall was
solid and invisible: from the field you looked in at the koi pond and
walked into air. What hid that was the fence standing beyond each end of
it, which made the opening read as a recess.

## Behavior

`field::wall`, `wall_pieces`, `wall_faces`, `wall_tiles`, `wall_tiles_for`,
`wall_laps` and `walling` are gone, with the drawing that fed off them.

`garden::west_wall` is the two pieces of the garden's west wall with the
way out between them. It is what stops you, through `garden::solid`, and
it is what is drawn, in `draw_the_outside`, in the garden's own plaster
with the garden's own two courses of cope on it. One list, two readers:
the drift this building has fought a dozen times is what put a solid wall
in the world with nothing drawn on it.

`field::in_the_wall` asks where that wall is rather than about its whole
plane, so the half metre of bare ground it keeps for a wall's footings is
seventeen metres of it and not six hundred.

## Acceptance criteria

- the only gap in the garden's west face is the way out — `field::tests::the_only_gap_in_the_west_face_is_the_way_out`
- walking east out of the field stays on the ground — `tests::walking_east_out_of_the_field_stays_on_the_ground`
- the far corner of the field has ground under it — `tests::the_far_corner_of_the_field_is_still_the_field`
- nothing is sown inside the wall's own thickness — `field::tests::nothing_is_sown_inside_the_wall`
- the field reads as a walled garden standing in grass — `tests::the_field_is_drawn`

### Verified by hand

Rendered from the field at eye height, from five metres off the wall, and
from Jake's own hundred-metre pose. The long line is gone from all three;
the garden presents a plastered wall with one wide doorway and the grass
runs clear past both its ends.

## Out of scope

**Where the planting stops.** `field::bears` is gated on `field::open`,
which is `x < field::starts`, so the trees and flowers still stop dead on
the line the fence stood on. From the air that edge is now the most
visible thing about the field. It is fault two of spec 0271 and it wants
`open` widened, which is also what says which room you are in and what
the camera is bounded to, so it is not a change to make in passing.
