# 0264 — One net a wall

**Status:** implemented
**Date:** 2026-12-11

## Goal

A wall of the baths carries the water's net for its whole length or
carries none of it, so there is nowhere for the net to stop in a line.

## Why there is anything to fix

Found by walking the room after [0263](0263-the-net-moves-every-frame.md),
not by Jake.

Standing in the tub looking at the west wall, the tiled niches came in
two kinds: lit across, and lit on one side with bare tile on the other
and a dead straight vertical boundary between. The boundary held the same
column over ninety rows of pixels, which is a straight edge and not a
dark patch of a net.

Rendered again with the sheets not drawn, the same wall is a smooth wash
from the sconces with no edge anywhere, so the edge was the sheet's.
Drawing one sheet at a time and differencing each against that control
names the two: one lights the wall up to z 33.5 and the next from z 36.5,
with three metres of bare tile between them.

That is the sheets being cut to their basins. The tub is 18 m of a wall
84 m long and the pool 50, each sheet ran exactly its own basin's length,
and the two never met. It had been so since the first build; what changed
is that 0263 raised the net onto the tile at strength, and an edge in
something too faint to see is not an edge anybody sees.

## Behavior

A sheet belongs to a wall rather than to a basin. A wall gets one if any
basin is within [`CAUSTIC_REACH`] of it, and that sheet runs the wall end
to end, so its ends are the room's corners.

Every stretch of every wall in this room is within nine metres of one
basin or the other, the eight metres beside the sauna included, which is
7.95 from the tub. So nothing is lit that the rule did not already say was
lit, and the question the rule answers is about the wall rather than about
the pair.

Six sheets become four: both long walls, and both short ones, each for the
one basin that reaches it. The pool is 28.95 m from the near end wall and
the tub 58 from the far one.

## Acceptance criteria

- a wall's net runs the whole of the wall, with no stretch of it bare — `spa::caustics::a_wall_is_netted_everywhere_but_behind_the_sauna`

  Was `no_wall_has_a_gap_in_its_net`, which counted the sheets on a wall
  and allowed one. Spec 0268 cuts the sauna out of the wall it stands
  against, so that wall carries three pieces now and a count says nothing
  about where the net is. The claim above is unchanged and the test asks
  the wall for it point by point instead.
- every sheet stands clear of its own wall and stays inside the room — `spa::caustics::every_sheet_stands_clear_of_its_wall_and_inside_the_room`
- every sheet faces the room it is lighting — `spa::caustics::every_sheet_is_wound_the_way_it_faces`
- the picture is still not in step with the piers that cut it — `spa::caustics::the_picture_is_not_in_step_with_the_piers`
- the baths still draw as the baths — `tests::the_baths_are_drawn`

## Out of scope

Whether the net should fade along a wall with distance from the water.
It fades going up, and along the wall it does not. The engine has no
per-vertex colour, so a fade along the length would be a run of quads each
with its own alpha, which is more draws and a staircase of its own. Four
flat sheets is the simpler thing and the room is one lit space.

The sconces and the piers stand on different pitches, 5.6 m against 4.2,
which is visible once the niches are lit across. Noticed here and left
alone.
