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
- Thirty-two pieces, sixteen each, one to a square and only on the two ranks
  each side. `chess::tests::the_pieces_stand_on_their_own_squares`
- The queens stand on their own colour, facing each other down one file.
  `chess::tests::the_queens_stand_on_their_own_colour`
- Six shapes in a set's own proportion, none of them over his own square.
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- And the knight is not a lathe. `chess::tests::a_knight_is_not_a_lathe`
- The set draws, close and off the corner. `tests::the_pieces_are_drawn`

## What this did not do, when it was written

**No game.** The board has no pieces on it and no rules behind it. Jake: *the game
itself we can get to later.*

**No room.** This is furniture standing on the wing's floor. The walls are the
wing's bare plaster, the light is the arcade's ceiling panels, and the study
next door is candlelit and dark: what makes this a room rather than a table in
a hall is the next piece of work, and it is the piece that will decide whether
anybody wants to sit down.

**The cross foot is a plain cross.** Two boxes, unshaped, where the rest of the
table is turned.

## 2026-12-27: the pieces, and the foot under them

Jake: *let's get back to chess.* Two of the three things the section
above left undone.

### Thirty-two pieces

A square is 0.07, which is a tournament board's, and a set is cut to
its board: the king stands at 1.4 squares and the pawn at 0.7, which
is the proportion every Staunton set has had since 1849. Six shapes,
five of them off the wheel at their own true size rather than one
turning scaled six ways, because a pawn is not a king shrunk.

**The knight is a swept section.** A horse's head is longer than it is
wide and its middle is not over its own foot, so no lathe makes one,
and a lathe knight is a pawn in a hat. `chess::knight_point` runs a
ring whose middle walks forward as it rises and which goes from round
at the base to long and narrow at the muzzle, which from above is
what a muzzle is. The slices are horizontal, so the neck has to lean
rather than lie down; at sixty degrees it is well inside that.

**The king's cross is two boxes.** It is the one thing on a chess piece
that no wheel makes, and a cross of two boxes is a cross rather than a
box standing in for one.

**Which file the queen stands on is the board's to say.** She is on
her own colour, so the pale one of the two middle files at the first
rank is hers, and `chess::queens_file` reads that off the chequer
rather than writing it down a second time. Change the picture and the
set follows it. Read the rank the other way and she is on the king's
square, which is the one mistake in a set-up that everybody who plays
sees at once; the control for that test is exactly that.

**The opening position and not a game half played.** The chairs are
drawn up at the board rather than pushed back, because they are
waiting for the people. A board set for a game that has not begun is
the same sentence; a board in the middle of one says the people have
gone.

**The pieces's two woods are not the board's two woods.** Boxwood and
walnut is what the squares are, and a set out of the same shop is a
set you cannot read: a walnut piece on a walnut square is one shape.
These stand off the squares in both directions, the pale over pale and
the dark nearer ebony than walnut, which is what every real set does
and for this reason.

### The cross foot

Two boxes, unshaped, under the most worked thing in the room. Four
arms now, one shape turned round the post four times: full at the post
and narrowing and lowering all the way out, coming to nothing at the
toe so the foot meets the boards rather than stopping above them.

**It still collides as two boxes.** What stops a shin is a pair of
slabs and what is drawn is the arms. A collider shaped like the thing
it stands for would be four swept solids where two boxes do, and the
toe a body walks its foot over is not worth the arithmetic. The two
pieces that carry the collider are drawn once between them, by the
first of the pair, so the cross is not laid twice.

## What this still does not do

**No rules.** The pieces stand where a set stands at the start and
nothing moves them. Whether this room ever holds a game you can play,
against what, is a separate question and a much larger one.

**Nothing on the mantel**, and the partition is still blank plaster on
the wing-hall side.


## 2026-12-27: stippling in the ceiling

Jake, off a clip taken standing in this room and looking up:
*stippling in the ceiling*. Blocks of grey over the whole lid, worse
the further up the room you looked, which is what a depth fight does
and not what a texture does.

Two exposed faces in one plane, which this building has now found
eight times. The arcade's own lid is a quad laid at `room::TALL`
over every piece of `Room::ceiling`, and `glass::floors` runs from
`room::TALL` up and is drawn as a cube by `glass::draw`. Both faces at
3.200 across the whole wing, and this room is the part of the wing you
stand still in with your head back.

The second paragraph of this spec already said which of the two should
win: *the ceiling over this is the wing's own floor slab*. So the lid
is not drawn where that slab is.

**Two questions that had one answer everywhere but the wing.**
`Room::ceiling` says what is over your head, which is what `lids`
wants and through it whether a body is indoors; cutting it there would
put the chess room out of doors. `Room::ceiling_drawn` says what has
to be drawn. Each says its own, and the cut is taken over the slab's
whole height rather than its own, because `minus` cuts in three
directions and the drawing reads a piece for its plan.

### Acceptance criteria

- Nothing of the lid is drawn where the wing's own floor slab is the
  ceiling. —
  `room::tests::the_wings_floor_is_the_only_ceiling_drawn_under_it`
- And the control, which is the same test's first half: the slab laps
  the lid by more than a metre, so there is something there to cut. —
  `room::tests::the_wings_floor_is_the_only_ceiling_drawn_under_it`
