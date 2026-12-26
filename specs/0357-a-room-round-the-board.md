# 0357 A room round the board

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, straight after spec 0356 put the table and chairs down: *now do the
room.*

## What was wrong

Spec 0356 said it in its own last section. The furniture was standing in a
bright bare hall under the arcade's ceiling panels, nine metres by twelve,
twelve metres from a candlelit study. The skill this building is furnished by
names four things a room needs, and it had one of them: a floor you can tell
from the walls. No wall treatment, no ceiling that is not grey, no fitting
with a reason, and no light of its own.

## Behavior

**A wall across the wing, six and a half metres off the south end.** That is
the only real choice here and it is where the room comes from: near enough
that two people at a board are in a room, far enough that they are not in a
cupboard. A cheek each side of a two-and-a-half-metre opening and a head over
it at 2.35. Each cheek is tied into the side wall it meets rather than butted
against it, so the two are one solid with no seam at the corner.

**No door.** A door would want opening and would shut a room nobody is keeping
anything in. What the head does is make the gap a way in rather than the place
the wall stopped.

**The study's panelling, all the way round.** Skirting, dado rail, cornice and
panels between, off `study::`, which is the same wood the shelves twelve metres
north of here are in. The drawing is the nook's own: spec 0006's panelling loop
is now `draw_a_panelled_wall` and both rooms call it, because a second copy of
it is a second account of what a panelled wall is.

**Beams across the ceiling.** Five of them, hung under the wing's floor slab,
which is otherwise a flat grey lid looked at from underneath.

**A rug under the table**, the nook's own rug and its own mesh, with no shine
on it: a rug is cloth, and the lamp hung over this one would be a hot spot in
it otherwise. It reaches a metre past the furniture and stops well short of
the walls, because a rug the size of the room is a floor.

**A shade hung low over the board, and sconces on the two side walls.** The
sconces are the study's at the study's height. The one over the board hangs at
two metres, which is over a standing head and well under the ceiling: a lamp at
ceiling height lights a room and a lamp over a board lights the board, and the
second is what a chess table under a lamp looks like. Every lamp in here is in
a fitting, which is the rule the baths broke twice.

## Acceptance criteria

- The rug lies on the boards, covers the furniture and does not reach the
  walls. `chess::tests::the_rug_lies_on_the_boards`
- The way in is wide enough to walk through, on the room's own line, tied into
  both side walls, with a head you can walk under.
  `chess::tests::the_way_in_is_a_way_in`
- Nothing of the room stands in the stair.
  `chess::tests::the_room_is_clear_of_the_way_up`

## What this does not do

**Nothing in it but the table.** Nine metres by six and a half with one table
on a rug is a room with the furniture of a room a quarter the size. A fireplace
on one of the side walls, with a chair each side of it, is what the space is
asking for and is the next piece of work.

**The wall is plaster both sides and panelled on one.** From the wing's hall it
is a blank face with an opening in it, which is honest but is not finished.

**No game.** Still.
