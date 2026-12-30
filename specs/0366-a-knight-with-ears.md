# 0366 A knight with ears

**Status:** implemented
**Date:** 2026-12-28

The ears are still spikes on the poll. They are two rods in the knight's
field since spec 0379 rather than a sweep of their own, so the criteria
below are read off the piece rather than off an ear.

## Goal

Jake, on the set spec 0365 crowned: *the 2d map queen isn't
aligned, the appearance of the pieces didn't change much and in 3d
the queen and rook have overly prominent crowns and the knight just
looks like a thumb.*

Four things, and one of them is a bug.

## The queen fell off her square

The panel works out where to stand a drawing by adding up its
quads' heights, which was the same number as the piece's height
while every quad was one band of a silhouette and they stacked
with no overlap. Spec 0365 put the battlement and the coronet in
as quads of their own at the top, and the queen's five points are
ten of them, so her total came out half again too big and the foot
it works out dropped her off the bottom of her square.

It asks how high the drawing reaches now, which is what it wanted
all along.

## The crowns were hats

A third smaller in every direction. These are the detail at the
top of a piece, not the piece's hat.

## The rook's wall was too thin to carry them

Its hollow was twenty millimetres across in a rim of
twenty-seven, so the wall carrying them was three and a half, and
six blocks standing on it read as beads laid round a ring rather
than as part of it. The hollow is a saucer now and the wall is
seven, which is what a rook's is.

(The blocks were not on that wall at all, which spec 0367 found:
they stood at twice their radius, in a ring half again wider than
the piece. This made the wall they should have been on the right
width, and nothing else.)

## The knight was a thumb

Its section is an ellipse swept up a spine, so the shape can have
a muzzle and a jaw, since each of those is a long section at a
height, and cannot have an ear, since an ear is two of something
at one height. What it had instead was a smooth taper to a point,
which is a thumb.

Two things fix it. The spine gets a head: a throat that deepens,
a muzzle that juts forward at its own height, a brow falling back
above it and a poll behind that, sixteen rows instead of fourteen.
And the ears are two boxes leaned back off the poll and splayed
out, which is the same answer as the king's cross and the rook's
battlement. `chess::crown` carries a rotation rather than an angle
round the axis, so it can place them.

The flat board draws one ear, because from the side one is behind
the other.

**And the back rank had to be re-spaced.** A set is six shapes in
a known order with daylight between them, and the ears put the
knight eight tenths of a millimetre over the bishop. The rook's
rim came down, the bishop's finial went up, and the knight lands
between them with four and a half millimetres either side. The
gate caught that, not the eye: at this size nobody sees a
millimetre, which is the whole reason the rule is written down as
a test.

## Acceptance criteria

- A drawing stands on its square, whatever its quads overlap. —
  `chess::tests::a_drawing_is_as_high_as_its_piece`
- The knight has ears and they are behind its neck. —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`
- A block still sits on the turning's rim and not past it. —
  `chess::tests::the_battlement_keeps_inside_the_rim`
- The knight is still not a lathe. —
  `chess::tests::a_knight_is_not_a_lathe`
- The six are still six, in order, with daylight between them. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The room still draws. — `tests::the_pieces_are_drawn`

## What this does not do

**The bishop keeps its plain mitre**, for the reason spec 0365
gives: the slit is a cut and nothing here subtracts a box from a
mesh.

**The queen's coronet is still a ring of small blocks** seen from
above, which is what a ring of small blocks is. Making them read
as a crown from up there means leaning them out, and leaning them
out is the opposite of what Jake asked for.

(Spec 0367 answered it the other way, once the ring was in the
right place: a turned collar under the blocks, which is continuous
because a wheel makes it.)
