# 0415 A board is nailed into the wall

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, off a clip: *stippling in the last clip*, and then *the village
wall*.

## Behavior

A building's `wide` and `long` are measured to the outside of its walls,
so `wide * 0.5` is exactly `walls.max.x`, which is the wall slab's own
outer face. The siding stood `BOARD_OUT` proud of that, measured from
that plane, which put every board's back precisely on it.

Two drawn faces in one plane. It is the fault this building has hit more
than any other, and `bands` has carried the rule in its own doc comment
since spec 0280: *a trim laid on a wall's face rather than a centimetre
into it is exactly that.* The skirting and the wall plate are both
buried for it. The siding was the one trim out here that was not.

So a board's back goes `BOARD_BURIED` into the wall. The box grows
inwards: the face you see does not move, and nothing about how the
village looks changes but the fault.

**It also fixes the corners.** The boards on a z face ran the building's
full width, ending exactly on the x faces' own plane; now those ends are
inside the x boards rather than on them.

## What it looked like, and why the shape of it was misleading

A fine diagonal moire over the barn's wall, with warm patches breaking
through in interlocking sawteeth. Ten centimetres of camera reorganised
the whole pattern, which is the one thing that tells a depth fight from
a texture.

It read as a band across the upper wall rather than as the whole wall,
and there is nothing at that height: the wall is seen at a grazing angle
and the fight only shows where the two faces happen to fall on opposite
sides of a depth step. Two hours went into looking for a thing at that
height. The `Part::Over` block does lap the top storey's wall slab in
the same plane, which is a real second instance of the same fault and
was found on the way, but hiding it changed not one pixel of this frame:
the boards cover it. It is left alone here rather than fixed blind.

## Acceptance criteria

- No board's back lies in the plane of the wall it is nailed to. —
  `village::boarded::a_board_is_nailed_into_the_wall_and_not_onto_it`
- And the face it shows stands exactly where it always did. —
  `village::boarded::the_face_a_board_shows_stands_where_it_always_did`

### Verified by hand

- `xanadu --day 40 --pose "-93.29 -1.54 -30.69 0.01 -73.8 6.6 48.2"`,
  which is Jake's own frame, and the same pose ten centimetres along:
  before, the two frames' patches have nothing in common; after, the
  grain stays put.

## Out of scope

`Part::Over` lapping the wall under it, described above. It is the same
fault and nobody can see it.

The general rule. Two boxes overlapping is fine and this building does
it everywhere; only two drawn faces in one plane are a fault, and a list
of boxes cannot say which faces are drawn. The test knows which, for
this one relationship.
