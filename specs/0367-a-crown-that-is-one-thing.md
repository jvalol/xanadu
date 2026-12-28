# 0367 A crown that is one thing

**Status:** implemented
**Date:** 2026-12-28

## Goal

Jake, on the set spec 0366 left: *let's fix the queen and rooks'
crowns. They should at least be connected in the queen's case and
maybe a bit smaller for the rook. this is just for the 3d, for 2d
it's a little hard to tell the king apart from the bishop.*

## The crowns stood at twice their radius

A profile table's second column is a diameter. `cellar::turned`
halves it, so a rook whose rim reads 0.0275 is thirteen and a half
millimetres from its axis. `chess::crown` read those numbers as
radii and placed its blocks at them.

So the rook's six merlons made a ring forty-one millimetres across
round a rim twenty-seven millimetres across, and the queen's eight
points a ring fifty-four millimetres across on a collar thirty-three
millimetres wide. Neither ring touched the piece it belonged to.
That is the whole of what Jake was looking at both times: *they
should at least be connected*, and before that *overly prominent*,
and before that a flower. Three rounds of shrinking and re-spacing
a ring that was in the wrong place.

**The test agreed with the fault.** `the_battlement_keeps_inside_the_rim`
compared a corner's distance from the axis against the profile's
undivided number, so it was asking whether a radius fitted inside a
diameter and the answer was yes. It halves now, and run against the
old constants it fails by a factor of two.

Everything the ring is made of was chosen against that doubled
piece, so the sizes go with the places: the rook's merlons are five
and a half millimetres across, five and seven tenths deep and seven
and a half tall, standing at ten and a third from the axis on a wall
that runs from six and three quarters to thirteen and three quarters.
Smaller than they were, which is the other half of what Jake asked
for.

## The queen gets a collar

Her points stood on a sloped shoulder, which is a point standing on
nothing you can see. The profile carries a straight wall now: seven
and a half millimetres of upright at the full thirty-three across,
turned with the rest of her, so it is continuous by construction.
Six teeth stand on it, ten and a half millimetres wide with three
millimetres of air between, rather than eight at five with
twenty-one. A tooth is now nearly four times the gap beside it and
the band under them is unbroken, which is what connected means on a
wheel: the one part of a crown a lathe can make, making it.

## The king on the flat board

His cross was folded into the bands of the silhouette, which is
honest and illegible. Four millimetres of upright is one pixel on a
thirty-seven pixel square, so his top came out as a taper with a
nick in it, and a taper is a bishop.

It comes out as two quads of its own, the way the battlement and the
coronet already do, at the drawing's proportions rather than the
room's: the upright is nearly twice its real thickness and the bar
three times its real span, with the bar set below the upright's top
so the upright shows above it.

**A true cross cannot read at this size and this is not one.** The
whole cross is four pixels tall on a glyph of twenty-eight, and the
outline that makes a dark piece readable on a dark square is two of
them wide, so every notch inside the cross is filled by its own
outline before it can be seen. What reads is the outer shape: a bar
wider than anything else on the piece, with a pip standing over it.
That is enough to tell him from the bishop, which is what was asked.

## Acceptance criteria

- A block stands on the turning's real rim, corners included, and is
  not flush with it. — `chess::tests::the_battlement_keeps_inside_the_rim`
- The drawn king is a bar over an upright and not a post. —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`
- A drawing still stands on its square. —
  `chess::tests::a_drawing_is_as_high_as_its_piece`
- The six are still six, in order, with daylight between them. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The room still draws. — `tests::the_pieces_are_drawn`

### Verified by hand

- The queen reads as a crown on a band rather than chips on a ring,
  and the rook as a wall with slots. —
  `./target/release/xanadu --pose "-7.03,0,-22.97,1.55,-137.4,-34.3,3"
  --picture-for 3 --picture-to /tmp/set.png`
- The drawn king is not the drawn bishop. — the same picture, left panel,
  back rank.

## Out of scope

**The bishop keeps its plain mitre**, for the reason 0365 gives: the
slit is a cut and nothing here subtracts a box from a mesh.

**The panel stays the size it is.** A bigger board would not help the
king: the outline is a fixed share of a square, so every proportion
on the glyph survives the change and so does the problem.
