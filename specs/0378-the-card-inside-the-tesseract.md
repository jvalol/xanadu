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

**One row, under *Inside the tesseract*.** WASD walks at a wall to go
through it, which is the one thing in this building where a wall is a door.
Nothing else in here changes: the arrows look around as they do everywhere,
the mouse looks around, and `the_map` already returns nothing inside, so the
row for M was never offered here.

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

**The way out is a thing you look at.** `aim::TESSERACT_LEAVING` read
*Press Enter to leave.* within reach of the plinth, and its own doc said why
it existed: inside the tesseract `what_i_see` gives nothing, so the sight
carries no prompt, *which is the half of the building that would have said
it anywhere else*. That is the fault, written down and then worked around
twice. So `what_i_see` gives something in there now: the four-dimensional
cube on the plinth in ana, `room::Seen::WayOut`, which lights the crosshair
and puts *The way out* on a plate under it with *Click or press enter to
leave* beneath, the same two lines every other thing in this building shows.
Enter leaves while that is in the sight and does nothing while it is not,
and `tesseract::at_the_plinth` is gone: how near you are standing was both
the rule for leaving and the rule for saying so, and neither is what it is
now.

## What standing in it found

The first build of this spec gave the card two rows, WASD and an Enter
reading *leave, at the plinth*, offered the whole time you were inside. Jake
stood in north with it up:

> this is wrong, pressing enter here does nothing and isn't intended to, at
> least not yet. also in the space where it does do something, the text is
> visible even when you aren't looking at the plinth. It would read better
> when looking at the tesseract inside the tesseract if it said something
> like "The way out". and opening the full help interferes with the text in
> the lower left pane.

Four faults, and the first two are one mistake. I had argued the row named
its own condition the way `R` does, and `keys::Needs` itself says that is
the honest way to be conditional several times a second. The difference is
that *what you are looking at* is answered wherever you stand and *at the
plinth* is a place you may not be, so in seven of the eight rooms the row
offered a key that does nothing. Sighting the way out answers all three of
the first faults at once: the row goes, the plate follows the crosshair
rather than your feet, and the thing has a name.

**The card was drawn twice with the full help open.** `here_lines` draws the
toy's group and `lines` drew it again at the head of the full list, so two
*Inside the tesseract* headings sat a few lines apart in two different
column widths. They are separate toggles and both can be up, which nothing
had stood in front of before. `keys::lines` takes `carded` now and skips the
group the card is already showing. The takeover stays either way: what that
is for is a general row saying a key means something it does not.

**The key moved to the bottom right.** The corner's plate grows down the
left as it is given more to say, and the full list reaches the floor of a
window. Bottom right is where this building has put a map since spec 0115,
and the one that lives there is `minimap`, which `Arcade::the_map` already
gives up inside the tesseract, so the two can never be on screen together.

## A correction to 0377

Spec 0377's out of scope section said that inside the tesseract *the arrows
walk you between cells*. They do not. `work_a_toy` has no arm for it, so the
arrows look around in there exactly as they do in the hall; walking at a
wall is WASD. That sentence was
written off a memory of the room rather than off the code, in a spec whose
own subject was a claim written off the dispatch instead of the screen.

## Out of scope

**The four squares in your hand.** They are a readout rather than a key, so
they stay in the standing line. If they ever get a key to show and hide
them, that key gets a row.

## Acceptance

- The card says a wall is a door, offers no key that does nothing in
  there, does not repeat itself under the full help, and is gone once you
  are out — `tests::the_tesseract_cards_the_way_out`
- Enter leaves while the way out is in the sight, and does nothing while
  it is not, nor in a room it does not stand in —
  `tests::enter_leaves_only_while_the_way_out_is_in_the_sight`
- Arriving leaves it in the sight, and turning your back puts it away —
  `tests::you_arrive_looking_at_the_way_out`
- The room's standing line names no key —
  `aim::tests::the_tesseracts_line_leaves_the_keys_to_the_card`
- No key is answered twice anywhere you can stand, inside the tesseract
  included — `keys::tests::a_key_has_one_answer_wherever_you_stand`
- Every row says something wherever it is offered —
  `keys::tests::every_row_offered_says_something`
- Every row is offered somewhere, and out in the field exactly the rows
  that belong there — `keys::tests::a_row_is_offered_where_it_is_worth_offering`
