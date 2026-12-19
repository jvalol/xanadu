# 0312 The deck runs the way you are going

**Status:** implemented
**Date:** 2026-12-19

## Goal

Keep Bifröst's deck in the picture coming down it, which spec 0300 said it
would and did not.

## What Jake saw

2026-12-19, off his own clip: *coming down the bridge jerks my view upwards
so i don't see the rainbow.*

Traced through the clip frame by frame, the descent is a sawtooth. He pushes
the view down to -25, to -42, and every time he lets go of the key it springs
back to **+30**, which is up the deck he has just left. He rode the whole
rainbow without seeing it.

## The fault

`deck_runs` applied the direction twice.

    let lead = steps_along(along, DECK_READS) * facing.signum();
    let next = (along + lead).clamp(0.0, 1.0);
    let runs = (ahead - here).normalize_or_zero() * facing.signum();

`next` is already the point ahead of you in the direction you are facing, so
`ahead - here` already runs that way. Turning it round a second time pointed
it back up the deck. Climbing, both signs are positive and nothing shows;
coming down, the view was held at plus thirty-eight where the deck falls at
minus thirty-eight.

## Why the test said it was fine

**It compared the assist against the assist.** Spec 0300's test asked
whether `self.pitch` was within half the frame of `deck_runs()`, and
`deck_runs` is what the window clamps the pitch to. The pitch cannot leave
the window, so the answer was yes whichever way the deck was pointing. It
was written two days before Jake saw this and it passed throughout.

The oracle is now where the body actually went that frame. Being carried
along the deck, the way you are moving **is** the deck, and it is the one
answer in the test that is not the one under test. With the sign fixed and
the oracle honest it reports 31.8 degrees off the middle of a frame that
holds thirty, so the window came down from twenty to fourteen: 25.8 going
up, 28.5 coming down.

**The view rides the window's lower edge.** Nothing pulls it to the middle,
by design, so a player who never touches the mouse sits `DECK_IN_VIEW` below
the deck's own line for the whole climb. That is what makes the number the
whole of the margin, and it is why twenty measured against the chord could
never fail.

## Behavior

Coming down, the view holds down the deck instead of springing up it. Jake's
own clip, replayed: the descent now settles around -70 where it settled at
+30.

## Acceptance criteria

- The deck's line stays inside the frame both ways, measured against the
  body's own travel. — `tests::riding_the_deck_keeps_it_in_the_frame`

### Verified by hand

- Ride down from the top without touching the mouse. The rainbow is in the
  picture the whole way.

## Out of scope

**Pulling the view to the middle of the window rather than letting it rest
on an edge.** It would make the margin the overshoot alone and let the
window go back out to twenty or thirty, but it takes the view off the player
while they are being carried, which the window exists not to do.

**The deck's shape**, which Jake raised the same day: an S curve coloured
like a rainbow, 78.7 degrees at its steepest, reading well from the ground
and strange underfoot. Spec 0310 records the numbers. Not a camera question.
