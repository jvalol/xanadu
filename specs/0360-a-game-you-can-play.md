# 0360 A game you can play

**Status:** implemented
**Date:** 2026-12-27

## Goal

Jake: *chess should be playable.*

Spec 0356 built the table, then the pieces, and wrote down both times
that there were no rules behind them: *whether this room ever holds a
game you can play, against what, is a separate question and a much
larger one.* This is that question, answered.

## What this is

Chess, played by hand, against the building.

You are white. Look at one of your pieces and press Return and it lifts
off its square. The squares it can go to are marked. Look at one and
press Return and the piece travels there and sets down. Black answers.
Taken pieces stand off the edge of the board on the side of whoever took
them.

Nothing else is added to the room. No clock, no board flip, no undo,
no list of what to do next.

## Why it is played by looking

**Because spec 0003's rule is that a room offers what you are looking
at.** This building has a crosshair and one verb. The gyroscope, the
metronome, the cube, the cradle and the watchman are all worked that
way, and a chess set worked some other way would be the only thing
here that is not. There is no second key and no menu.

**One ray and one answer.** `chess::square_i_see` returns the square
under the sight, whether a piece is standing on it or not: a piece is on
a square and pointing at the piece is pointing at the square. That is
what makes taking a piece the same gesture as moving to an empty one,
which is what it is on a real board. The ray is cast at a box the
height of the tallest piece over each occupied square, and at the
board's own plane everywhere else, so pointing at a king's crown
answers with the king's square rather than with the square two ranks
behind it that the plane alone would give.

**R starts a new game**, which is spec 0101's verb and not a new one.
What R does everywhere in this building is put back what you are
looking at.

## The rules are all of them

Castling on both sides, with all five of its conditions. En passant,
including the rank it is legal on and the one move it is legal for.
Promotion. Check, checkmate and stalemate. The fifty-move rule,
threefold repetition and insufficient material.

**Because a game that is nearly chess is not a game.** A set that
refuses a legal castle, or allows a king to stay in check, is a set
you stop trusting on the move it happens, and from then on every
refusal is the program's fault rather than yours. This is the one
part of this work where nearly right is worth nothing, which is why
the rules are tested against positions rather than only against
themselves: `board::tests::perft_from_the_start` and its neighbours
count the legal move tree to a known depth, which is how chess
programs have been checked since the 1970s and which catches every
one of castling, en passant, promotion and pinned pieces at once.

**A queen, always.** A promoting pawn becomes a queen with nothing
asked. The alternative is a chooser hanging in the air over a chess
board, which is a menu, and underpromotion decides about one game in
five hundred. Said here so that the next person to read it knows it
was a decision.

## The opponent

**It thinks a root move a frame.** Not on a thread of its own,
which is how this was written first and is wrong: a browser has one
thread, `std::thread::scope` panics the moment it spawns under wasm,
and `bands` is the only module in this repo allowed to spawn at all.
`bands::tests::only_this_module_spawns_anything` reads the source
and fails on any other, and it failed on this. The account of why
that test exists is in `bands.rs`: four copies of the shape were
written before one was loaded in a browser.

A whole search inside one frame would stop the building for a tenth
of a second every move. So the work is cut where it is already a
loop rather than a recursion. Each frame takes the next move of the
root list, searches that one subtree, and stops; a pass over the
list is one whole depth, and the best of it is kept and put at the
front so the next depth is cheaper. A reply takes one to two
seconds, which reads as thinking, and no frame does more than one
root move.

**A depth is kept or thrown away whole**, because a half-searched
depth is worse than the one below it: the moves it has not looked at
are the ones the ordering thought were worst, and one of them may be
the only one that does not lose a queen. That also makes the frame's
slice the strength knob, since the search stops at the first subtree
too big to fit in one.

**It is not strong and does not pretend to be.** Alpha-beta over a
material and piece-square evaluation, ordered captures first, with a
quiescence search on takes so it does not hang a queen to the
horizon, to a fixed node budget. It will take a hanging piece and find
a mate in one, and it will not see a three-move combination. What it
is for is that the board answers.

**Twenty-five thousand nodes a frame**, picked by timing rather
than by taste. The worst single frame over three positions is 20
milliseconds and the average is under one, since most root subtrees
at a shallow depth are nothing. At a tenth of the total budget it
played a pointless rook's pawn in an ending where it should have
been pushing a passed pawn; at this it pushes the pawn, and plays
the same moves a search with no clock on it plays.

## What it says

**In notation, not in prose.** `kociemba::says` prints "R2" rather
than a sentence about the cube, and for the same reason: chess has
its own account of itself, and a move list down the side of a board
is what a real game has beside it. Check is a `+`, mate is a `#`,
and the result is `1-0`, `0-1` or `1/2-1/2`.

The few lines that are words rather than notation are in `tells.rs`
under the signature, where everything this building says to anybody
already lives.

## You play white, and you arrive on white's side

The pieces were built with white on the board's `-z` side, which is the
side the `chess` landmark did not stand you on: it was written to
show the table off and put you at the corner opposite. White moves
first, so `--go chess` now stands you off white's near corner
instead. The same corner view, the other end of the table.

## Acceptance criteria

- The rules are chess. —
  `board::tests::perft_from_the_start`,
  `board::tests::perft_from_a_position_full_of_special_moves`
- A king may not be left in check, and its own test is the control:
  a move generator that ignores check gives a different count. —
  `board::tests::perft_from_the_start`
- Castling has all five of its conditions. —
  `board::tests::a_castle_wants_all_five_of_its_conditions`
- En passant is legal on the one move it is legal on. —
  `board::tests::en_passant_is_gone_the_move_after`
- Checkmate and stalemate are told apart. —
  `board::tests::a_mate_and_a_stalemate_are_not_the_same_nothing`
- A game can be drawn without either side being mated. —
  `board::tests::three_ways_to_draw_a_game`
- The opponent plays a legal move from any position it is given, and
  takes a piece that is handed to it. —
  `board::tests::the_opponent_takes_what_is_left_hanging`
- The moves are written the way a player writes them, including the
  two that need a piece told apart from its twin. —
  `board::tests::a_move_is_written_the_way_it_is_spoken`
- The set on the table and the position in the rules start the same
  game, which is the queen's file read once rather than twice. —
  `board::tests::the_board_and_the_set_open_the_same_way`
- The sight answers with the square a piece stands on rather than the
  square behind it. —
  `chess::sight::the_sight_reads_a_piece_as_its_own_square`
- A piece lifted and put down is on the square you pointed at, and the
  board agrees. — `tests::a_piece_goes_where_you_put_it`
- The opponent answers a move played by hand, which is the
  thinking, the slicing and the landing all wired to each other. —
  `tests::a_piece_goes_where_you_put_it`
- The room draws it. — `tests::the_pieces_are_drawn`

## What this does not do

**No board flip, no undo, no clock, no openings.** Each is a thing a
chess program has and a chess set does not.

**You cannot play black**, because the building plays whichever side
you are not and it is not asked.

**The pieces do not know they are being watched.** A lifted piece hangs
over its square rather than riding your sight, because a piece carried
on the crosshair is a piece between you and the board.

**No move list on show.** What is said under the sight is the last
move and the state, and the game keeps the whole list but nothing
draws it. A sheet of notation beside the board is a thing a real
game has and would want somewhere to live, which is a question about
the room rather than about the game.
