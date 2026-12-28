# 0369 A piece with sloping sides

**Status:** implemented
**Date:** 2026-12-28

## Goal

Jake, on the board in the corner after spec 0368 grew it and took its
bands from 28 to 48: *2d needs improvement in the engine then. Retro
blocky is cool but I think this is a case for far higher detail.*

He is right about where the fault was. 0368 made the panel bigger and
the line thinner and both helped, but the staircase it left is not a
resolution problem and no amount of resolution was going to touch it.

## A stack of rectangles is a staircase at any size

A drawn piece was a stack of bars: the profile binned by height, one
rectangle a band, each as wide as the widest the profile got inside
that band. The only edge a rectangle has is horizontal or vertical, so
every band boundary is a step. At 28 bands a bishop had 28 steps and at
480 he would have 480 smaller ones, which is a finer staircase and not
a curve.

The engine had no other 2D shape. Engine spec 0167 adds one:
`push_corners` takes four points directly, so a band between two
heights can be a trapezoid.

## Rungs rather than bars

`chess::silhouette` returns `bands + 1` rungs instead of `bands` bars.
A rung is where the piece's two edges are at one height, and the band
between two rungs is the trapezoid that joins them. The sloping sides
are now the shape rather than an approximation of it.

The span at a rung is read over a window one band wide rather than at
the height itself, which is the same robustness the bins had and for
the same reason: a profile is read evenly along its rows rather than
evenly up its height, so no sample lands on a given height, and two
rows at one height are a flat face. A flat face comes out as two rungs
a band apart with very different spans, which draws as a step because
it is one.

What stands on the turning is unchanged. A merlon, a coronet's tooth
and the king's arms are blocks with air between them rather than bands
of a silhouette, so they are still rectangles.

## The line is stroked, not grown

The first cut grew each band sideways by the line's width. That is
right only where the edge is steep. The knight's muzzle slopes a few
degrees off level, and a sideways push of a point and a quarter moved
that edge along itself and hardly at all across itself: his outline
came out as a row of dots with the muzzle bare between them, which is
in the pictures from the attempt.

So the boundary is walked as one closed polygon, up the right side and
down the left, and each segment gets a quad a line wide laid on its
outward side. Taken round that way the outward side is the same turn of
the direction at every segment, which is what makes it one rule rather
than a case per edge. Each segment runs on by half a line at both ends,
so the turn between two of them is covered rather than left as a notch.

## Acceptance criteria

- A drawing reaches exactly as high as the piece it draws, with the
  turning alone short for the three that carry a block above it —
  `chess::tests::a_drawing_is_as_high_as_its_piece`.
- Every piece is its own shape, no piece is missing most of its rungs,
  a king stands half again over a pawn, and the knight is the one drawn
  off the middle — `chess::sight::every_piece_has_an_outline_of_its_own`.
- A turned piece's rungs are even about its axis and its crown blocks
  pair off across it, with the knight as the control —
  `chess::sight::every_piece_has_an_outline_of_its_own`.
- The engine keeps the corners it is given, and a quad and a shape go
  into one draw. Held in blitzkit by engine spec 0167, which names its
  own tests; this building cannot cite them.
- The room draws what the reference picture says it draws —
  `tests::the_pieces_are_drawn`.

## Verified by hand

```
/Users/jake/Developer/blitzkit-project/target/release/xanadu --pose "-7.70,0,-22.95,1.55,180,-42,1.2" --record
```

Both back ranks are curves rather than steps, and the outline runs
unbroken round the knight's muzzle.

## Out of scope

**Anti-aliasing.** The overlay pass draws at one sample, so a sloping
edge is a hard edge. It is far less of one than a 48-step staircase
was, and the cost of fixing it properly is in engine spec 0167's own
out-of-scope section. Worth a look at the picture before it is worth
the bandwidth.

**The bishop's slit**, still, and still for the same reason: it is a
cut, and nothing here subtracts a box from a mesh.
