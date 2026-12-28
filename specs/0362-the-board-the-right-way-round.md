# 0362 The board the right way round

**Status:** implemented
**Date:** 2026-12-27

## Goal

Jake, looking at the panel from spec 0361 and the table under it at
the same time: *the positions on the 3d table and the 2d one are
mirrored.*

He is right, and the panel is not the one at fault. Putting the two
boards side by side is what made a week-old error visible, which is
the whole argument for the panel over again.

## What was wrong

Three faults with one root, and the root is that nothing held the
picture of the board to the rule the pieces are laid out by.

**The files ran the wrong way.** `chess::square` counted the a file
up in x. White stands at the board's least z and looks up it, so his
left hand points at the greater x: the a file was on white's right.
Every board ever made puts it on his left, and the doc comment on
that very function said "by file from white's left" while the
arithmetic under it said the opposite.

**a1 was pale.** `square_is_pale` was even, so the whole chequer came
out the negative of a chess board. White on the right is not a
convention anybody chose; it is how a board is made.

**The white queen stood on e1 and her king on d1.** This one follows
from the last. She is found by reading the chequer at her own two
files, which is right and is spec 0356's own design, so a negative
board put her on the negative square. It is the one mistake in a
set-up that anybody who plays sees from the door.

## Why nothing caught it

The doc comment on `chess::square` has named a test that holds the
picture to the pieces since spec 0356. Nobody ever wrote it, and the
name it gave was in a module that does not exist.

`check-specs` reads the specs and checks that every test a spec names
exists. It does not read doc comments, so a test cited in one is
cited for ever and never missed. Everything else about the board
passed the whole time: the pieces were on distinct squares, the queen
was on her own colour, the picture agreed with the rule. Each of
those was true of a board that was the mirror image of a chess board.

The second half is that the picture and the rule were two pieces of
arithmetic that happened to agree. `chequer` worked the parity out
again in picture coordinates, so neither could tell the other it was
wrong.

## What changed

- `chess::square` counts the file down in x, so the a file is on
  white's left.
- `square_is_pale` is odd, so a1 is dark and h1 is pale.
- `chequer` is painted square by square, asking `square_is_pale` once
  per square, so there is one account of which squares are pale.
- `chess::texel_of` says which block of the picture a square is drawn
  by. The picture's own origin was found by painting two blocks of it
  red and green and looking at the table, rather than reasoned out
  from a cube's texture coordinates.
- `chess::square_of` is `square` read backwards, written beside it.
  Three tests had been recovering a square from a piece's position by
  dividing through from the board's least corner, which is that
  inverse spelled out three times; the day the files moved, all three
  read every piece mirrored and two of them went on passing.

## Acceptance criteria

- Every square the pieces stand on is the colour the picture draws it,
  read where the square actually is in the world. —
  `chess::sight::the_pieces_stand_on_the_squares_the_picture_draws`
- a1 is dark and h1 is pale. —
  `chess::sight::the_pieces_stand_on_the_squares_the_picture_draws`
- White's queen is on d1 and her king on e1. —
  `chess::sight::the_queen_is_on_her_own_file`
- The queens still stand on their own colour. —
  `chess::tests::the_queens_stand_on_their_own_colour`

## The controls

Each half was broken on its own and the test watched to fail, because
two redundant halves of one fix pass when either is reverted alone.
Running the files the old way, making a1 pale again, and flipping
`texel_of` and nothing else each failed, and each said which square
was the wrong colour.

## What this does not do

**It does not letter the board.** No ranks down the side and no files
along the bottom, on the table or on the panel. The sight line says
which square the cursor is on in words, which is the one place a
letter is needed.
