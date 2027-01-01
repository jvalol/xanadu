# 0423 The deck lets go of a body standing still

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake, 2027-01-01, at the foot of the bridge looking up it: *my look up
got pushed back down a couple times.*

## What was holding it

Spec 0300 keeps the deck you are being carried along inside the frame,
and spec 0414 made that yield to a hand on the view and come back once
the hand comes off. Neither is wrong here. What was wrong is the
question that decides whether you are being carried at all.

It was whether the body had moved since the last frame, by any amount at
all: a tenth of a millimetre. A body stood on the deck re-settles by
about that much every frame for as long as it stands there, so the hold
was on the whole time anybody stood still anywhere on the deck.

And the deck is level where it leaves the ground. The window is fourteen
degrees either side of the line it reads half a second ahead, and half a
second at walking pace down there is eleven metres of flat approach, so
the window sat on the horizon. The clip has him pushing the view up to
74 degrees and watching it sink back to 13.2, which is the top edge of
that window to the tenth of a degree, with the rainbow going up out of
sight in front of him.

## What it is now

A pace, and not a displacement. A fifth of a walk is two hundred times
the settling and a fifth of the slowest thing that is really travel.
Walking up the deck still counts, the ride counts by a wide margin, and
standing still does not.

The ride's own pace eases on from nothing over `bridge::EASES_OVER`, so
the first moment of stepping onto it is under the bar. That costs
nothing: the hold ramps in over `DECK_LETS_GO` whatever the pace is.

## Acceptance criteria

- Standing still on the deck, a view you set stays where you put it. —
  `tests::standing_at_the_foot_keeps_the_view_you_set`
- Being carried, the deck is still kept in the frame. —
  `tests::riding_the_deck_keeps_it_in_the_frame`
- And still takes the view back once you stop tilting. —
  `tests::the_deck_takes_the_view_back_once_you_stop`

## Out of scope

The window itself, and where it points at the foot. Reading the line
half a second ahead is right for the ride, which is what it was written
for, and at the foot at walking pace it reads the flat. Nobody is held
there now, so it costs nothing, but a body walking up the first hundred
metres is still shown a window on the horizon rather than on the climb.
