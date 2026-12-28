# 0365 A rook looks like a rook

**Status:** implemented
**Date:** 2026-12-28

## Goal

Jake, on the set spec 0364 waxed and grounded: *both 2d and 3d
boards could have more detailed pieces.*

## A lathe cannot make a rook

Everything in this set comes off `cellar::turned`, which sweeps a
profile round an axis, so everything it makes is the same all the
way round. Three parts of a chess set are not. The king's cross
has been a pair of boxes since the set went in. The other two were
simply missing: the rook was a cylinder with a hollow, and the
queen was a ball on a stem with a flange under it.

So the battlement and the coronet go in as boxes, the way the
cross does. They stand on the rim rather than being cut out of it,
which is the same shape the other way about and the one this
engine can draw, since nothing here subtracts a box from a mesh.

## Three wrong rooks

**A tab.** Seven millimetres up and ten across is wider than it is
tall, and a ring of those is the teeth of a cog.

**Half wall and half gap.** Eight merlons at nine and a half
millimetres round a rim of a hundred and forty-eight left gaps the
same width as the blocks, which is still a cog. A real rook is a
wall with four or five slots cut in it, so the wall has to be what
you see and the gaps the exception. Six of them, with the gaps
well under half the step. (Spec 0366 settled the sizes, after
Jake called the first set of them too prominent. Spec 0367 found
that every millimetre in this section was read off a table of
diameters as though it were a radius, so the ring it describes was
never where the piece was.)

**A flower.** A box across a circle is a chord, so a merlon's
corners reach further from the axis than its middle does. With its
face level with the rim, every corner stood proud and the ring
read as a star. The face sits back far enough that the corners
clear the rim too, and the inside sits inside the cup's wall
rather than meeting it, because two faces in one plane that are
both on show speckle as you move.

## And the flat board

The silhouette is a stack of bars, one per band of height, so
asking it to widen its top band by the battlement's width draws a
goblet. That is not a detail that got lost; it is the opposite
drawing. **The gaps are what makes it a rook**, and have been in
every diagram for two hundred years.

So the blocks are their own quads with air between them, three for
a rook and five for a queen. The room draws the real ring, six of
each since 0367; this draws what reads at thirty pixels across,
and crowding the real count in would be a grey smear.

The queen's points then came out as a second rook, because five
blocks in a row with small gaps is a battlement whatever you call
it. Hers are mostly gap now, and each is two quads with the upper
one half the width, since a quad cannot come to a point and a
stepped spike at this size reads as one.

## Acceptance criteria

- A block stands on the turning's rim and not past it, corners
  included, and is not flush with it. —
  `chess::tests::the_battlement_keeps_inside_the_rim`
- The flat drawing has air between the blocks, and the queen is
  not drawn as the rook. —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`
- Nothing else grew one. —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`
- Every piece still has an outline of its own in the panel. —
  `chess::sight::every_piece_has_an_outline_of_its_own`
- The room still draws. — `tests::the_pieces_are_drawn`

## What this does not do

**The bishop keeps its plain mitre.** The slit is a cut, and this
engine has no way to take material out of a mesh, so the only
honest version of it would be building the mitre from two halves
with a gap. That is a bigger change than the rest of this spec put
together and the bishop is already the one piece nothing else
looks like.

**The knight is unchanged.** It is swept from a side view rather
than turned, so it is the one piece a lathe was never the
constraint on.
