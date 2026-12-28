# 0368 The panel is only quads

**Status:** implemented
**Date:** 2026-12-28

## Goal

Jake, told that growing the board in the corner would not make the
drawn king legible: *certainly we can make the 2d board higher
resolution. Wouldn't it just be an overlay on the 3d?*

He is right on both counts, and the answer he was given was wrong.

## It is an overlay, and it has no resolution to run out of

`Arcade::draw_the_board` pushes quads. There is no texture behind
the panel, no render target and nothing pre-drawn: a square is a
quad, a piece is a stack of them, and the whole thing is laid over
the finished frame in points. Spec 0142 is what makes those points
rather than pixels, so on Jake's screen every number here is already
drawn into twice as many pixels as it names, and an offscreen
picture, which runs at a scale of one, understates what he sees by
half.

So "higher resolution" is not a bigger image. It is three numbers,
and two of them had never been looked at.

## The line was a share of a square, which is why growing it did nothing

`chess::DIAGRAM_LINE` was written as `across * 0.055`: a twentieth
of a square, at every size. It is what stands a near-black piece off
a dark square, and a printed diagram has drawn it for two hundred
years, so having it at all is not in question.

Having it scale is. The king's cross is a few millimetres of a
hundred-millimetre piece, and the line that fills its notch grew at
exactly the rate the notch did, so the panel could be made as large
as the window and the cross would never open. That is what was said
here last round, as a reason the panel's size was not worth
changing, and it was only true because of a choice nobody had made
on purpose.

A line is a line. It is 1.25 points now, which is two and a half
pixels of Jake's screen and one and a quarter of an ordinary
monitor's, and it does not move when the board does.

## Three hundred and four was the first number that fitted

`chess::PANEL` is 420 points rather than 304. Nothing chose 304: it
was what sat beside the minimap without arguing. At 304 a square was
37 points and a piece 30, so the whole king was drawn in less height
than this paragraph's line spacing. At 420 a square is 52 and a
piece 41, and the panel still stops well short of the middle of the
frame, where the table is.

`chess::BARS` is 48 rather than 28, and is public now. It is how
finely a profile is read into bars, which is the one number here
that is a resolution: at 420 it puts a band at seven tenths of a
point, under a pixel of any screen. It was written out three times,
twice in tests and once where the drawing happens, which is this
building's oldest fault and was holding the other two numbers
hostage. A bigger panel with 28 bands is the same drawing with
fatter steps.

## The king is a cross now

The pale pip standing over the arms is the whole of what says cross
rather than cap, and `DIAGRAM_LINE` used to eat it whole: 2.85
points of line over 2.1 points of pip.

Lowering the arms cannot buy it back. The bar already sits about a
millimetre off the shoulder the cross grows out of, and dropping it
further merges the two into a flat cap, which is a thing that was
tried and looked at. So the upright is drawn a quarter taller than
the room's, the same licence the three merlons and five points
already take, and the king has the room for it: he reaches 0.100 of
`TALLEST`'s 0.105 and this takes him to 0.104. The pip is 3.9 points
against a line of 1.25.

## Acceptance criteria

- The pale pip over the king's arms is wider than twice the line
  drawn round him, measured in points at the panel the room draws —
  `chess::tests::the_king_keeps_a_pip_over_his_arms`, which carries
  its own control: the same arithmetic against a line of a
  twentieth of a square fails.
- The drawn king is an upright and a pair of arms, and the arms are
  half again wider than the upright —
  `chess::tests::a_crowned_piece_is_drawn_with_gaps_in_its_top`.
- A drawing is no higher than the piece it draws, so the panel
  stands it in its square — `chess::tests::a_drawing_is_as_high_as_its_piece`.
- Every piece on the panel is still its own shape —
  `chess::sight::every_piece_has_an_outline_of_its_own`.
- The room draws what the reference picture says it draws —
  `tests::the_pieces_are_drawn`.

## Verified by hand

```
/Users/jake/Developer/blitzkit-project/target/release/xanadu --pose "-7.70,0,-22.95,1.55,180,-42,1.2" --record
```

Both back ranks read at a glance: a rook with slots in its wall, a
knight's head, a bishop's mitre, a notched coronet and a cross.

## Out of scope

**The bishop's slit.** Still a cut, and nothing here subtracts a box
from a mesh. The honest version is two halves with a gap.

**The three merlons and five points the drawing uses.** Half the
argument for them was that the real six of each would be a smear at
thirty points, and at forty-one that half is gone. The other half is
that a printed diagram draws three and five at any size, which is
not a resolution claim and does not expire.

**A cap on the panel's size in a short window.** The minimap has
none either, and no window anybody runs this in is short enough for
it to matter.
