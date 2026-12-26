# 0356 A table for chess

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake: *let's build a room for playing chess. Start with just the table and
chairs, propose locations for the room. The game itself we can get to later.*

Four locations were offered and he picked off the study.

## Where it is

**The wing's ground storey**, which is the study's own room carried on. The
nook and the storey under the wing are one room, open the whole 7.5 metres
between them since Jake had the wall between them taken out, so this needs no
new door and no new wall. Spec 0114 left that floor empty and said what it was
for in Jake's own words: *room for more building space on the ground floor.*

The other three were a pocket west of the study, 4.3 by 3 behind the
bookcases; the cellar's far end; and the garden, with the board cut into a
stone table. The pocket is the only one that would have been tight.

**At the middle of the floor the stair leaves.** The flight climbs south out
of the nook's end wall and stops at z -13.70, and everything south of that is
nine metres by twelve with nothing in it. The place is taken off the stair's
own treads rather than written down, so it stays the middle of that floor if
the flight ever moves.

## What is in it

**A pedestal table.** Four legs put a leg where each of two people wants a
knee, which is why every chess table made for a house has one post in the
middle of it. A turned baluster on a cross foot, under a square top.

**The board is let into the top and does not lie on it.** Two exposed faces in
one plane fight, and this building has found that seven times; a board laid on
a table is the eighth, with the speckle moving as you walk round it. Fourteen
millimetres of it are inside the top and six are proud.

**The chequer is a picture and not sixty-four boxes.** A cube's face takes a
texture nought to one, which for once is exactly what is wanted: one board, one
face, one draw. Boxwood and walnut, with no border in the picture, because the
frame round the squares is the table.

**Two chairs, drawn up at it.** Turned front legs, the back stiles carried
down to the floor in one piece, a seat, a top rail and a rail across the small
of the back. Nobody is sitting in them and they are at the board rather than a
metre back, because a chair pushed back is a chair somebody has left.

**The study's wood and the study's boards.** `aim::BOOKCASE` and the five cut
figures of `carpet::grained`, which are what the shelves twelve metres north
of here are made of. A chess table in its own colour would be a chess table
standing in the study rather than the study's chess table. Nothing was added
to `aim`.

**One lathe profile for the pedestal and the chairs' legs.** A chair leg and a
table's post are the same shape at two sizes in any house where one hand made
both.

`--go chess` stands you off the corner of it. Square on you are behind a chair
and a chair back fills the lower half of the frame.

## Acceptance criteria

- The board is sunk into the top, proud of it, and framed by it.
  `chess::tests::the_board_is_sunk_into_the_top`
- A body can get round all four sides. `chess::tests::you_can_walk_round_the_table`
- The two chairs are square to the board and face each other.
  `chess::tests::the_two_chairs_are_at_the_board`

## What this does not do

**No game.** The board has no men on it and no rules behind it. Jake: *the game
itself we can get to later.*

**No room.** This is furniture standing on the wing's floor. The walls are the
wing's bare plaster, the light is the arcade's ceiling panels, and the study
next door is candlelit and dark: what makes this a room rather than a table in
a hall is the next piece of work, and it is the piece that will decide whether
anybody wants to sit down.

**The cross foot is a plain cross.** Two boxes, unshaped, where the rest of the
table is turned.
