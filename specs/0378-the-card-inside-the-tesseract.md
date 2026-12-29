# 0378 The card inside the tesseract

**Status:** implemented
**Date:** 2026-12-29

Spec 0377 left one thing on the plinth row without a card, and Jake named
it: *do the tesseract card.*

Inside spec 0021's eight rooms the standing line is not `aim::HELP` at all.
It is `aim::TESSERACT_HELP`, a sentence naming WASD, the mouse and Escape,
with three facts about the room threaded through it. That is the same
sentence spec 0376 deleted twice over for the chess board, written before
there was a card to put the keys on.

## What is built

**Two rows, under *Inside the tesseract*.** WASD walks at a wall to go
through it, which is the one thing in this building where a wall is a door,
and Enter leaves at the plinth. Nothing else in here changes: the arrows
look around as they do everywhere, the mouse looks around, and `the_map`
already returns nothing inside, so the row for M was never offered here.

**The room is the thing, and that is not a change of mind.** Spec 0376 says
the card belongs to the toy and not to the room it stands in, on Jake's *is
it this room or this object, game, or puzzle?* The chess room has a fire and
two chairs in it and neither changes a key. A cell of the tesseract has four
walls, a floor and a plinth, and every one of those is the puzzle. Naming
the room here is naming the thing.

**The standing line keeps what is not a key.** What is left of
`TESSERACT_HELP` is three facts, and a person who has walked in needs all
three: each wall shows what stands in the room through it, the four squares
in your hand are those four walls with the one in front of you on top, and
the floor is the room you came from. The clause *so walk at the one you
want* was the sentence doing the card's job, and it is the card's row now.

**`aim::TESSERACT_LEAVING` is gone.** It read *Press Enter to leave.* within
reach of the plinth, and its own doc says why it existed: inside the
tesseract `what_i_see` gives nothing, so the sight carries no prompt, *which
is the half of the building that would have said it anywhere else*. The card
is that half now. Left in, the room would name Enter in two places in one
frame, which is the fault spec 0376 found in the dive's plaque and spec 0377
found on the plinth plates.

What goes with it is a line that appeared as you walked up to the plinth.
The row is up the whole time instead and says where leaving happens, which
is how `R` and the general `Enter` row have been conditional since spec 0116:
in their own words, rather than by coming and going.

## A correction to 0377

Spec 0377's out of scope section said that inside the tesseract *the arrows
walk you between cells*. They do not. `work_a_toy` has no arm for it and
`what_i_see` returns nothing inside, so the arrows look around in there
exactly as they do in the hall; walking at a wall is WASD. That sentence was
written off a memory of the room rather than off the code, in a spec whose
own subject was a claim written off the dispatch instead of the screen.

## Out of scope

**The four squares in your hand.** They are a readout rather than a key, so
they stay in the standing line. If they ever get a key to show and hide
them, that key gets a row.

## Acceptance

- The card says how to get through a wall and how to leave, and is gone
  once you are out — `tests::the_tesseract_cards_the_way_out`
- The room's standing line names no key —
  `aim::tests::the_tesseracts_line_leaves_the_keys_to_the_card`
- No key is answered twice anywhere you can stand, inside the tesseract
  included — `keys::tests::a_key_has_one_answer_wherever_you_stand`
- Every row says something wherever it is offered —
  `keys::tests::every_row_offered_says_something`
- Every row is offered somewhere, and out in the field exactly the rows
  that belong there — `keys::tests::a_row_is_offered_where_it_is_worth_offering`
