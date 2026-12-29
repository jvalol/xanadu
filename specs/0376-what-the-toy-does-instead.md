# 0376 What the toy does instead

**Status:** implemented
**Date:** 2026-12-29

Jake, having walked up to the chess board and read the sentence in the corner:

> what i really want is a bullet list of key presses. Like the help menu, but
> for something like chess where you're playing it in world a concise but also
> toggleable list of what keys do what [...] a user who navigated to chess
> knows enough about the world in which it lives, but chess and the mandelbrot
> exhibit change the user interface promise.

That last line is the whole spec. The corner's standing line is a promise:
WASD walks, the mouse looks, the arrows look around or work the toy. Two
things in the building break it. On the chess board the arrows walk a square
and Return lifts a piece. In the mandelbrot's dive the arrows swim and Shift
takes you down. Something that breaks a promise owes you a new one, on
screen, without being asked.

**And it is the toy that owes it, not the room.** Jake, reading K's row in
the list: *is it this room or this object, game, or puzzle? I think it
should be specific to what is targeted, not the entire room.* The chess room
has a fire and two chairs in it and neither changes a key. The board does.
The word in the code is `aim::HELP`'s own, which has said *to work the toy
you are looking at* since it was written, so there is one word for this
rather than a second invented for it.

**And no string says it.** Jake, reading that word in a row on screen:
*it's stronger conceptually in code as a short word that covers the ideas,
but user facing is going to be confusing. chess is a game. the arcade is
games. the gallery is exhibits, statues and a painting showing structures
created by math. etc. they aren't all toys.* He is right: the category is
a thing the code needs and the reader does not. `keys::naming` is what the
screen reads and it names the thing in front of you, *Playing chess* or
*Exploring the mandelbrot set*.

**And K's row names it too.** The first fix gave K *show the keys for what
you are using*, which dodges the category by saying nothing. Jake: *"show
the keys for what you are using" could easily be "show the keys to play
chess" or "show the keys to navigate mandelbrot" or "show the keys to play
with the sierpinski triangle" etc. in general, user facing language should
be specific.* So `Bound` carries `per_toy`, a second set of words a row can
say when something is in hand, and one row uses it. The row is offered only
with a toy in hand, which it has to be anyway: with nothing in hand there is
no card, and a row offering a key that does nothing is the thing
`keys::Needs` was written to stop.

**`aim::HELP` loses the word as well**, on Jake's *yeah change HELP too*. It
is the one line in the building that cannot be specific, since it is drawn
before you have walked up to anything, so it names no kind at all rather
than the wrong one: *to work what you are looking at*.

## What is built

**A card over the plate, up by default, and K puts it away.** It is the
corner's own plate rather than a panel somewhere else, for spec 0116's
reason: the corner is where somebody already looks to find out what to
press. It sits above the full list behind H, because what changed is read
before what has always been true.

The two differ in what they answer. H answers *what can I press*, which is a
question somebody asks once, so it waits to be asked. The card answers *what
just changed*, which is a question somebody does not know to ask, so it is up
and K is the way down.

**The rows live in `keys::BOUND` with everything else**, in a third group,
`Group::Toy`, each with a `Needs` naming its toy. The list already filtered
by where you stand; this is that mechanism with a heading over it and a
reader of its own, `keys::here_lines`, that draws the group alone.

**A toy's row takes the general row's place while you have it.** The
arrows are three rows now and only one of them is ever up. Without that the
list would say the arrows look around and walk a board, four lines apart, and
a reader would believe neither.

**One toy at a time, as a type.** `Here` carried a bool a toy, which can
say you are at the chess board and in the mandelbrot's dive at once. That is
not a place, and the first thing the test that walks every combination found
was the arrows answered twice in it. `Option<Changes>` cannot describe it.

**The board's rows are up exactly when the board in the corner is.**
`keys::Needs` has said since spec 0116 that a row hung on what the crosshair
has crossed is not a list changing as you walk but a list flickering, so the
first build of this put the card on your feet, within reach of the table.
Jake, from a step back: *here i'm not yet engaging the board. the 2d board
isn't showing so the text to interact with it shouldn't either.* He is right
and the rule still is: what makes a sight-hung row flicker is that nothing on
screen explains it, and the panel appearing is that explanation. So the panel,
V and the card all read `Arcade::playing_the_board`, one account, and the
spec 0375 version where V was on the sight and its row was not is the fault
this is written against.

**The heading is the toy's own name for what you are doing.** The first
build headed the card "Here, instead", which Jake read and sent back:
*"Here, instead" conveys no meaningful information. something like "Playing
Chess" but for mandelbrot obviously it would be different, they're not
playing. maybe "exploring the mandelbrot set" or something similar.* So
`keys::naming` takes the room rather than the group, and the heading says
*Playing chess* at the table and *Exploring the mandelbrot set* in the dive.
A heading that fits every toy says nothing about the one in front of you.

**The board in the corner hangs under the writing.** The 2D board was
centred down the window, which cleared the one line of help it was written
beside. A card of eight rows reaches past that and the two sat over each
other: *the hud interferes though with the miniboard, can't really read
either there.* The corner's plate hands its own bottom down to
`chess::panel`, rather than anything guessing a height, because what is on
the plate changes with the room and with the size of the writing. Clamped at
the bottom so a window too short for both puts the board on the floor of it.

**The two sentences the card replaces are gone.** `aim::CHESS_HELP` and
`aim::CHESS_STUDY_HELP` said in prose what the card says in rows. A sentence
naming four keys has to be unpicked into four keys by the reader, and two
places saying what the arrows do is how they come to disagree.

## Out of scope

**The shapes on their plinths still list their own keys.** `display_holding`
says the arrows, the shift pair and Enter on the plate beside each one, the
same way the window's plaque did. They have no rows on the card yet, so
nothing is said twice; the day they get rows is the day that plate goes the
same way the window's did.

**A card for the tesseract and the system**, both of which have a help line
of their own and neither of which Jake named.

## What standing in it found

The rows for the dive were written off the dispatch and not off the screen,
which is a thing this spec said out loud and should have made nobody
comfortable. Standing in it on the 29th of December found three faults in
one frame, none of which a test would have caught.

**The plaque was saying it already.** `tells::WINDOW_HELD_KEYS` listed the
arrows, the shift pair and Enter on a plate at the bottom of the same
screen, from spec 0039. So the dive told you the keys twice at once, which
is the fault this spec is written against, committed by this spec. The
plaque is a plaque again and says only how far in you are, which is the
thing only it knows.

**One row was wrong.** It said Shift worked *with the arrows*, and
`aimed_and_moved` reads only `up` while Shift is held, so left and right do
nothing there. The plaque's own wording was the accurate one and has been
taken for the row.

**Enter and Return were both on screen naming one key.** The plaque said
Enter, the card said Return, `tells.rs` said Enter throughout. Jake: *prefer
enter over return*. Every row that named that key says Enter now.

## Acceptance

- The board in the corner clears the writing above it, at every plate
  height and in a window too short for both —
  `chess::tests::the_board_in_the_corner_hangs_under_the_writing`
- The plaque says how far in you are, carries no keys, and keeps no join
  where its keys were, and still says how to take hold when you have let
  go — `mandel::tests::the_plaque_says_how_far_in_and_nothing_about_keys`
- The card says what the board does and nothing of the leaned-in set, and
  then the other way about once you lean in, and nothing at all out in the
  field, and K puts it away —
  `tests::the_chess_room_cards_what_it_does_differently`
- No key is answered twice anywhere you can stand —
  `keys::tests::a_key_has_one_answer_wherever_you_stand`
- Every row is offered somewhere, and out in the field exactly the rows that
  belong there — `keys::tests::a_row_is_offered_where_it_is_worth_offering`
- The descriptions still start in one column —
  `keys::tests::what_each_key_does_starts_in_one_column`
- K is in the list, like every other key the building answers to —
  `keys::tests::every_key_the_arcade_binds_is_in_the_list`
