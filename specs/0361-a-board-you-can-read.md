# 0361 A board you can read

**Status:** implemented
**Date:** 2026-12-27

## Goal

Jake, having played spec 0360: *it's a little hard to play, maybe the
mechanism should be a 2d board overlay, similar to the minimap but
playable.*

He is right twice over, and the two halves are separate faults.

**A square is seven centimetres.** The far rank is a metre from your
eye and a few pixels of mouse travel, so picking one with a crosshair
is fine motor work. Spec 0360 put the sight on a box over each piece for
exactly this reason and it is not enough: the box is still seven
centimetres.

**A board seen from a chair is a board you cannot read.** The far half
is foreshortened to nothing and the pieces in front stand in the way of
the pieces behind. Every book of chess ever printed is drawn from
directly above, and that is not a stylistic choice.

## What this is

A chess diagram at the left of the screen, up whenever the sight is on
the board, with the arrows walking a cursor square by square and
Return acting on the square the cursor is on.

## Why the arrows

**Because they are already the key.** Spec 0003's rule is that a room
offers what you are looking at, and the arrows work the toy the sight
is on and walk you when it is on nothing. The cube takes them, the
gyroscope takes them. A board that took them is the board behaving
like everything else here, and no key had to be invented.

It splits the gesture at the right place. Looking roughly at the board
says you are playing and sets the cursor where you looked, so a rough
aim gets you near the square you meant; the arrows do the last step or
two, which is the part a mouse is bad at. After that the sight is only
saying that you are still at the table.

## The glyphs are the pieces

**Not letters and not a picture of a chess piece.** The six shapes are
already written down, as the tables the lathe reads, and a turned
piece's outline is that table mirrored about its own axis. The knight's
is his swept section seen from the side, which is the view a book of
diagrams draws him in anyway. So the glyph on the panel is the piece on
the table by construction, and there is no second account of what a
bishop looks like to keep in step with the first.

Binned by height rather than read row by row, because a profile is
read evenly across its rows and two rows at one height are a flat
face: a rook's hollow top and a base's underside are both that, and
row by row they come back as bars of no height.

**Near white and near black with a line round them**, which is not the
two woods the pieces are turned from. A walnut piece on a walnut square is
one shape, which is the argument spec 0356 answered for the set; on a
flat panel with no light on it the same argument bites harder, and a
printed diagram has answered it with an outline for two hundred years.

**The squares are the board's own two shades**, read off the same two
bytes the chequer texture is made of, through the transfer that
texture is uploaded with. The diagram is the board rather than a
second opinion about what colour it is.

## What it does not replace

**The set.** Everything on the panel comes off the same game the pieces
on the table come off, so the two cannot disagree. The pieces still lift,
still travel, still stand off the edge of the board when they are
taken, and the squares a lifted piece may go to are marked in both
places from one list.

## What this found

Two numbers that look like one. The panel scales every glyph by the
tallest a piece stands, and spec 0360 pointed a piece out by a box of
the same height, so the obvious thing was to call them one constant.
They are not. `TALLEST` was ninety millimetres while the king over
his cross stands a hundred, and raising it for the panel's sake
raised the sight boxes with it: the taller boxes on the near rank
began swallowing the rank behind them, and the sight on white's
king's pawn came back as his king. The gate found it, in
`tests::a_piece_goes_where_you_put_it`.

So `TALLEST` is how tall the tallest piece is and `SIGHT_TALL` is how
much of a piece you have to be looking at to have named him. They
happened to agree, which is the case where a number is written
twice.

## Acceptance criteria

- The arrows walk the cursor and not your head, and only while the
  sight is on the board. —
  `tests::the_arrows_walk_the_board_rather_than_your_head`
- Walking the arrows onto a square and pressing Return plays the move,
  which is the whole gesture. — `tests::a_piece_goes_where_you_put_it`
- Every piece on the panel is his own shape, and the knight is the one
  drawn from the side. —
  `chess::sight::every_piece_has_an_outline_of_its_own`
- No piece's glyph stands taller than the number the panel scales
  them all by. —
  `chess::sight::every_piece_has_an_outline_of_its_own`

## What this does not do

**No mouse on the panel.** The cursor is the only pointer, because two
ways to say one thing is how the toys in this building have gone wrong
before.

**It is not a window you open.** There is no mode and no key to get
in or out: look at the board and it is there, look away and it is
gone, the same as the sight line under it.

**It does not show the move list, the clock or the pieces off the board.**
The first is kept and not drawn, the second does not exist, and the
third is on the table where you can see it.
