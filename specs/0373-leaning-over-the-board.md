# 0373 Leaning over the board

**Status:** implemented
**Date:** 2026-12-28

## Goal

The wheel leans you in over the chess set, close enough to see it, turning
round it with the mouse, with the panel still up and still playable.

Jake, with the board and the panel in one frame: *there should be some way to
get 3d view in all its glory, zoom in and rotate while keeping the overlay.*

## Behavior

**The complaint is true and it is the room's fault.** A piece is three
centimetres and the nearest you may stand is a chair half a metre back, so the
set that specs 0364 to 0372 went into is a thumbnail from the only place the
building lets you be. Everything that was built into those pieces, the
knight's throat, its mane, the mitre's slit, is under a pixel from there.

**No mode and no new key.** The wheel is the gesture, and it was the one
gesture the building had not spent: `mouse_wheel` has been on the engine's
`Game` since it was written and nothing here implemented it. Scrolling in
slides the eye off your own head onto an orbit of the board; scrolling back
out puts it where it was. There is nothing to enter and nothing to leave,
because at nought `chess::studied` hands back the eye and the facing it was
given, to the bit.

**Both halves move together.** The eye travels to the orbit and the look turns
onto the middle of the board over the same number, so a view part of the way
in is a view and not a lurch. By the end the mouse turns you round the board
rather than turning your head, which is the rotate half of what he asked for.

**It lives in `looking_from` and `facing`.** Those are the two the whole
building asks: the sight, the lamps, the ear, and the one place that sets the
frame's camera. Leaning in there rather than in `draw` is what keeps the panel
up, since the sight is cast from the leaned-in eye and so still lands on a
square. That is the overlay half, and it falls out rather than being arranged.

**Above the table whatever the mouse says.** An orbit read straight from a
look that goes upward puts the eye under the board, where there is nothing to
see and no way out but the wheel. The eye is held two centimetres over the
table, and the look is still aimed at the middle from wherever it ends up, so
the worst case is a grazing view across the set.

**Walking lets go of it**, because wanting to walk is the whole of what
leaving means. So does being more than two metres from the board, which is
what `--pose`, the tour and the walk home all do without touching a key.

**Eased over 0.12 s**, because a trackpad arrives smooth and a mouse arrives
in notches of a sixteenth of the way. Read straight, one gesture would be a
glide on one and a series of jumps on the other.

## Acceptance criteria

- At nought the eye and the look are the ones it was given, exactly. —
  `chess::tests::leaning_in_at_nought_is_where_you_stood`
- All the way in it is an orbit at `STUDY_NEAR`, aimed at the board, and above
  the table from every look including upward. —
  `chess::tests::leaning_all_the_way_in_is_an_orbit_above_the_table`
- The wheel takes you in from the board, the sight still finds a square from
  in there, and W brings the eye home. —
  `tests::v_takes_the_board_and_hands_it_back` (the wheel was the way in
  until spec 0375 gave the mode a key, which renamed this)
- And the wheel does nothing anywhere else. —
  `tests::the_wheel_does_nothing_away_from_the_board`

### Verified by hand

- The set reads from in there. — run `./stand --go chess`, look at the board
  and scroll in.

## Out of scope

**Telling anybody it is there.** The building's help line is room-aware
already, for the reason written over `aim::HELP`: a line about a room should
be true in the room you are in. The chess room has no line of its own and a
gesture nobody is told about is a gesture nobody finds. That is copy, and copy
is Jake's, so it waits for him rather than shipping in my words.

**Leaning in on anything else.** The gesture asks the sight for a chess
square, so it is the board's and nothing else's. The globe, the gyroscope and
the cube would each want their own middle and their own near distance, and
none of them is three centimetres tall.
