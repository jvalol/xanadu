# 0384 The corridor is shut by its bookcase

**Status:** implemented
**Date:** 2026-12-30

## Goal

The corridor of mirrors has one opening, and the opening is a bookcase that
swings. Shut, there is no line from anywhere outside to any of its glass, so
the eight renders of the world it costs buy nothing.

## Behavior

A fifth question on the gate: the corridor's glass is open to an eye when the
leaf is off its frame, or when the eye is already inside the corridor's four
walls.

Any crack counts rather than some fraction of a swing. A leaf one degree off
its frame does show a sliver of the room beyond, and the swing takes a tenth
of a second: a threshold would be a number to tune and a pop to go with it.

A body already in the corridor usually has the leaf shut behind it, which is
why being inside is the other half.

This also takes the lid off spec 0383's floor question, which was a band from
the corridor's floor to its lid. The nook's floor is 1.55 above the
corridor's, so a standing eye in the nook reads 3.10 against a lid at 3.20 and
passed that band by ten centimetres rather than by the argument. Jump with the
bookcase open and the mirrors went out in the air and came back on landing.
Nothing indoors stands over the lid and the garden is answered by
`out_of_doors`, so the top half of the band bought the pop and nothing else.

## Acceptance criteria

- The nook is outside the corridor, has nothing of it open to it while the
  leaf is shut, has it open when the leaf is off its frame, and keeps it while
  jumping. A body in the corridor keeps it with the leaf shut behind it. —
  `mirrors::tests::the_nook_pays_nothing_while_the_bookcase_is_shut`
- The gate asks the question rather than only naming it in a comment. —
  `tests::the_mirrors_ask_what_floor_you_are_on`

### Verified by hand

- The nook costs what the rest of that floor costs. Run `--go nook --cost`:
  19.03 ms and worst 25.88 before this, 4.40 and 5.01 after.
- The corridor still shows its mirrors from inside, with the leaf shut behind
  you. Run `--go mirrors`.

## Out of scope

Whether the reflections should fade in with the swing rather than appear with
it. They appear, which is what a mirror behind an opening door does.
