# 0375 The board is a mode you take

**Status:** implemented
**Date:** 2026-12-29

## Goal

Leaning over the board becomes a mode with all three axes in it, a key of its
own to get in and out, and the keys written on the screen while you are
there.

Jake, having played with spec 0373: *being able to translate, not just rotate
and zoom should work. It might need to be its own play mode, and when those
actions are possible they should have text on screen to explain.* And then,
having played with the first cut of this: *there should be full rotational
and positional control of the board when I take control of it. That means an
extra degree of freedom somehow because I still need to be able to reengage
the room outside the chessboard and go back to walking the world. Also the
key presses to do all this should be on display in the hud.*

## Behavior

**V takes the board's view and hands it back.** 0373 had the wheel do both,
which is one gesture carrying the mode and the zoom at once, and the moment
there were three axes inside the mode that conflation was the thing in the
way. A mode wants a door that is not one of the things you do inside it. V
is live only where the sight is on a square, which is the same thing the
panel asks, so the key works exactly where the thing it works on is. Handing
it back is live anywhere, because a view you can only leave from somewhere is
a view you can be stuck in.

**The mouse turns you round the set.** Unchanged from 0373: the eye is placed
at a distance along the look, so turning your head swings you round the board
rather than looking away from it. The pitch limit is the building's own, 74
degrees, which is as near straight down as makes any difference.

**WASD slides the point it turns about, across the board.** 150 mm a second
and 450 with Shift, which is two squares a second and six. It stops 220 mm
off the middle in each of x and z, squared off rather than a radius because a
board is. 0373 had the four keys drop the lean, which made it a thing you
fell out of the moment you reached for anything.

**The wheel takes the view in and out**, from 85 mm off the board to 520. Near
fills the view with four squares; far is a little past where you were
standing, so scrolling out is never a way of getting stuck at arm's length.

**Letting go forgets the slide and the distance**, so taking the board twice
is taking the same board both times.

**And H's list carries the key**, with a `Needs` of its own so the row
shows where the key is live, which is at the board or holding it. A list
that names a key the building will not answer to is worse than no list.

**And the corner says all of it.** Two lines of their own, chosen the way
`aim::HELP` and `aim::SYSTEM_HELP` already are and for the reason written
over them: a line about a room should be true in the room you are in. One at
the board, naming the arrows, Return and V; one while holding it, naming the
mouse, WASD, Shift, the wheel and V. They are the only place any of this is
written down.

**The copy is drafted and not his.** Both lines carry `[COPY - Jake]`, so
`check-voice` holds the push until he has read them. Spec 0373 left the room
with no line at all rather than ship my words; he has since asked for the
words, which is the ask and not the approval.

## Acceptance criteria

- V takes the board only from the board, ends in an orbit of it, keeps the
  panel up, and hands the view back. —
  `tests::v_takes_the_board_and_hands_it_back`
- Neither V nor the wheel does anything from outside the room. —
  `tests::the_wheel_does_nothing_away_from_the_board`
- WASD slides the view and not the body, stops at the board's edge, and is
  forgotten on standing up. — `tests::walking_slides_the_leaned_in_view`
- The wheel moves the eye, stops at both ends, and is forgotten on standing
  up. — `tests::the_wheel_takes_the_board_s_view_in_and_out`
- The corner carries the board's line at the board, the mode's line while
  holding it, and the building's own anywhere else. —
  `tests::the_chess_room_cards_what_it_does_differently (spec 0376 replaced the two lines this named with a card, and took the test with them)`
- Both new lines fit on their plate. —
  `aim::tests::every_line_of_text_sits_on_its_plate`
- The key the building answers to is in H's list. —
  `keys::tests::every_key_the_arcade_binds_is_in_the_list`

### Verified by hand

- The slide goes where you expect from where you are turned to. — run
  `./stand --go chess`, press V and hold D.

## Out of scope

**A line in the readout.** `mode: walk` is the going, which is walk, fly or
god, and holding the board is not one of those. Two kinds of mode on one line
would need a word for each pair and the corner already carries the answer.

**Raising or lowering what it turns about.** The slide stays on the board's
plane. Lifting that point is a second number with nothing to aim it at, and
the mouse already chooses how far above the set you orbit.

**Escape as the way out.** Escape quits the building, everywhere, and a key
that means one thing in one room is the kind of surprise that costs more than
the second key it saves.
