# 0382 No wall of the baths lies in the cellar's

**Status:** implemented
**Date:** 2026-12-30

## Goal

The way down to the baths is cut through a wall the two rooms share, so the
shaft's own walls and the cellar's meet inside it. They meet without ever
putting two faces in one plane, which the engine resolves per pixel and per
frame and which reads as a crawling speckle.

## Behavior

The shaft's two side walls start half the wall's thickness back from the
opening's near face, so each one ends inside the cellar's wall rather than in
its surface. Nothing opens up: over that 15 cm the cellar's own wall lines the
opening, and always did.

The shaft's lid stops a whole wall's thickness back, clear of the cellar
entirely. Its soffit is the shaft's ceiling and stands `LINTEL` over the
cellar's floor, which is exactly where the cellar's lintel soffit is; run back
under that lintel the two soffits are one plane over the door. Over the wall
there is nothing for a lid to keep out, because over the wall there is the
wall.

Two faces in one plane are only a fault when both look the same way. A floor
that stops where a wall starts puts its far face against that wall's near face,
and whichever side you stand on, the other is behind it. This building is made
of those joints.

## Acceptance criteria

- No face of the baths' walls lies in a face of the cellar's stone, where the
  two boxes overlap in the other two axes and the faces look the same way. —
  `spa::tests::no_wall_of_this_room_lies_in_a_wall_of_the_cellar`

### Verified by hand

- The reveal down each side of the baths door is clean from across the
  billiards table. Run

  `--fly --god --pose "-22.15 -3.0 -8.2 1.55 180.0 -20.0 0.3"`

  and look at the two blue strips flanking the door. Before this they carried a
  brown sawtooth down their length. It was clean from four metres away, which
  is why it took a picture from across the room to find.

## Out of scope

Other pairs of rooms. This names the cellar and the baths because that is the
pair that shares a wall with a hole in it; the test is written against those two
box lists and not as a rule over the whole building.
