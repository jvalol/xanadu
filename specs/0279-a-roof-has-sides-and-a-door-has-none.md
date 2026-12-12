# 0279: a roof has sides and a door has none

**Status:** implemented
**Date:** 2026-12-12

## Goal

Standing in the barn, the roof is over you and the doorway is a hole.

## Why there is anything to fix

Jake, with a clip taken inside the barn: *the roof has no sides and the
door has boards or something across it.* Both are true and both are older
than the barn's furniture.

### The roof has no sides

Spec 0068 draws a roof as two pitches leaning on each other, and nothing
has ever closed the triangle they leave at each end. Every building in the
village has had an open gable under its eaves since it was built. From the
street it is a dark recess under an oversail and easy to miss.

From inside the barn it is the sky, because of a second fault that spec
0277 put in. The ceiling slab is inset half a wall so its own sides are
buried rather than lying in the walls' planes, and the walls stopped at the
ceiling's underside. That left a ring open all the way round the top of
every room: half a wall wide, a wall deep. The barn is the one building
with no storey over its ground floor, so it is the one room where that ring
looks straight into the roof space, and through the open gable at the sky.

### The door has boards across it

The barn wears boards rather than render, per spec 0068's second round, and
`village::boarding` lays them over the whole of each wall. Spec 0277 cut
the doorway out of the wall and out of the stone course, and the course is
the thing the rendered buildings wear. Nobody cut the boards, so the barn's
siding was drawn straight across the hole Jake had just walked through.

## Behavior

`village::wall_slabs` runs a wall to the top of the ceiling rather than to
its underside, which closes the ring. The ceiling stays inset and now sits
in a hole in the middle of the walls.

`village::gables` is the triangle at each end of a roof, drawn with
`valhalla::gable_mesh`, which is exactly this shape and was already in the
building. It is one surface with one side, so each end gets two: one facing
out and one facing in `GABLE_DEEP` behind it, the second turned about `y`
rather than scaled by a negative, which is the thing that turns a mesh
inside out quietly. A gable wears the building's own render.

`village::boarding` cuts its boards at the doorway with
`cut_for_the_doorway`, which is the same function the wall and the stone
course use. Three things are cut by one opening now.

## What holds it

- `village::tests::nothing_of_a_room_is_open_at_the_ceiling` samples a grid
  over each building's whole footprint at the height of its ceiling slab
  and wants every point inside something. Control: the walls back at the
  ceiling's underside, and it names the barn's corner.
- `village::tests::nothing_is_laid_across_an_opening` builds the opening as
  a box and wants no board overlapping it. Control: the cut taken out, and
  it names the board. It was `no_board_is_laid_across_a_doorway` here, and
  spec 0281 widened it to every opening and everything laid over one.

  It asks about the opening and not about its middle point, because a point
  says nothing here: the doorway's own point lies exactly on the boards'
  inner face, and a hand higher or lower it falls in the gap between two
  courses. Written that way it passed with the cut removed.

Five picture tests moved and were blessed: the four village shots and the
bridge, which looks across the field at the village's roofs.

## What this is not

The gable is the roof's wall and not its boarding. The barn's gables wear
the same flat render its walls wear under their siding, where its walls
wear boards.
