# 0377 A shape in your hands

**Status:** implemented
**Date:** 2026-12-29

Spec 0376 wrote its own next fault into its out of scope section:

> **The shapes on their plinths still list their own keys.**
> `display_holding` says the arrows, the shift pair and Enter on the plate
> beside each one, the same way the window's plaque did. They have no rows
> on the card yet, so nothing is said twice; the day they get rows is the
> day that plate goes the same way the window's did.

This is that day. Jake, asked whether to do it: *yeah do it*.

A shape in your hands breaks the standing promise exactly the way the dive
does. The mouse stops looking around and turns the shape instead, the arrows
stop looking around and turn it too, Shift with up or down winds its knob,
and Enter lets go of whatever the sight has since wandered onto. Four keys,
none of them doing what the corner's standing line says they do.

## What is built

**Three rows on the card, under *Turning the Klein bottle*.** The mouse
turns it, the arrows turn it and wind the knob with Shift held, and Enter
lets go. `Changes::Shape` is the toy, carrying the two answers the rows need:
what the thing is called, and which knob it has.

**Shift keeps its general row.** The dive and the leaned-in set each take
Shift over, and both are views you stand still in. The gallery is a room you
are standing in with a shape at arm's length, and Shift still runs there, so
a row saying it winds a knob and nothing else would be a row that lies. The
knob goes in the arrows' own row instead, the way `+ and -` already carries
two jobs in one row and for the reason written over it: a key may be in one
row only, so the row says both.

**The plate keeps the one thing only it knows**, which is where the knob
stands: *Depth 2 of 4*, *Thickness 1 of 4*, *Drawn see-through*. Not held,
it still says how to take hold, the same way the window's plaque does.

**`display::knob_says` is gone and the words are in `tells.rs`.** That
function is named in `tells`'s own module doc as one that *reads a state
this file would have to be handed whole, and stays with it*, which is the
claim 2026-12-22 already found to be wrong about `mandel::says` and is
wrong here for the same reason. What the line needs is a knob, a ceiling and
which of three readings to use, not a `Display`. Left where it was it was
the gallery's only copy guarded by a marker and nothing behind it, since
`display.rs` is outside `.copy-files`.

**Which knob a shape has is its own question.** `display::knob_kind` joins
`display::knob_runs`, and the two split the six shapes nearly but not quite
the same way: the Sierpinski tetrahedron and the Menger sponge both have a
depth and their runs stop at five and three. Two questions whose answers
happen to agree each say their own, which is the second half of the rule
`cellar::stair_foot` is the first half of.

## The names, in one place

The plate's title read `klein`, which is the string the row's layout is
keyed on. Meanwhile the tesseract's plinths have said *A Klein bottle: one
surface, and no inside.* since spec 0021, and `keys::naming` wants *Turning
the Klein bottle* in the same frame as the plate.

Jake: *I would say go with the names used in the tesseract, but yeah name
them in one place.*

So `tells::shape_called` is the one place, and it gives the tesseract's
names: teapot, Klein bottle, Sierpinski tetrahedron, Menger sponge, Hilbert
curve. The plate's title reads it, the card's heading reads it, and K's row
reads it, so the three cannot disagree. Spec 0376's own example of a
specific row was *show the keys to play with the sierpinski triangle*, and
the shape is a tetrahedron: `blitzkit_shapes::sierpinski` builds four copies
of a tetrahedron and its own module says so.

**The tesseract's four lines stay literals, held by a test.** They are
sentences rather than names, two of them with a clause after the colon that
is the whole point of the line, and `on_the_plinth` returning a built string
would unsign fourteen hundred lines of a signed file to change nothing on
screen. What stops the two accounts drifting is
`tesseract::tests::the_plinths_and_the_gallery_call_a_shape_one_thing`,
which is the shape `./check-listings` already has: a second account held
against the first by a test rather than merged into it.

## Out of scope

**The tesseract's own card.** Inside it a wall is a door and Enter at the
plinth is the way out, which is another changed promise and another spec.
It is the sixth thing on the row and it is a door rather than a shape you
hold, so none of the rows here reach it.

This paragraph said *the arrows walk you between cells*, which is wrong:
the arrows look around in there exactly as they do everywhere, and walking
at a wall is WASD. Corrected on the day, in spec 0378, which is the card
itself.

## Acceptance

- The card says what a shape in your hands does, names the shape in its
  heading, and is gone once you let go —
  `tests::the_gallery_cards_the_shape_in_your_hands`
- The plate says where the knob stands and carries no keys, and still says
  how to take hold when your hands are empty —
  `tests::the_plate_beside_a_shape_says_its_knob_and_no_keys`
- Each of the three knobs reads in its own words —
  `tells::tests::a_knob_says_what_kind_of_knob_it_is`
- The plate, the card and the tesseract call a shape one thing —
  `tesseract::tests::the_plinths_and_the_gallery_call_a_shape_one_thing`
- No key is answered twice anywhere you can stand, a shape in hand included
  — `keys::tests::a_key_has_one_answer_wherever_you_stand`
- Every row says something wherever it is offered —
  `keys::tests::every_row_offered_says_something`
- Every row is offered somewhere, and out in the field exactly the rows that
  belong there — `keys::tests::a_row_is_offered_where_it_is_worth_offering`
