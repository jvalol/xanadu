# 0418 The crane fetches the next piece up

**Status:** implemented
**Date:** 2027-01-01

## Goal

Jake: *the gantry reloading with a pop is the most noticeable thing.*

## Behavior

The stone's height came straight off `laying`, so the frame a span
landed on, the stone stopped being two metres above the deck and started
being under the jib, with nothing in between.

Now the crane fetches it up, over `GANTRY_HAULS`, on the lay's own
number run backwards so there is only ever one line for the stone to be
on. Smoothstepped, so it neither starts nor stops with a jerk.

**It comes up out of the same place the last one went into.** At the
bottom of its travel the stone is behind the parapet, which is what
takes the laid one out of sight, so the next one rises out from behind
that rather than appearing in open air. Nothing on this crane arrives or
leaves where you can see it happen, which is why fetching it up from
the deck is right and lifting an empty hook and then filling it would
not be.

A stone is only fetched where one is owed. `slung` reads a stone on the
line as a stone to lay, so hauling with nothing owed would put a piece
in the sling that cannot be laid.

## What it measured

Frame to frame at the gantry, across the fifty milliseconds the lay ends
in, as the mean change over the picture:

| | before | after |
| --- | --- | --- |
| the frame the span lands on | 2.38 | 0.20 |
| the frames either side | 0.43 and 0.08 | 0.43 and 0.08 |

So the landing frame used to move five times what its neighbours did and
now moves less than one of them.

## Acceptance criteria

- The stone walks its line from the deck to the jib without a step, over
  a lay and the reload after it, frame by frame at sixty a second. —
  `bridge::tests::the_crane_fetches_the_next_piece_up`

### Verified by hand

- `./stand "-476.04 264.25 15.94 265.78 -97.4 7.7 31.4" --spans 2
  --owed 4 --walking`, Enter, and stand under the jib through the lay
  and the fetch.

## Out of scope

The plate's line, which changes from *laying the next piece* to *press
Enter to lay it* in one frame while the stone is still on its way up.
Text does not move, the line is true the moment it changes, and holding
it back would be writing new copy for a second and a half of waiting.

## A note on the test

Reading `laying` to pick the branch and then winding inside it puts the
stone in two places on the frame the wind completes, because the wind
is what makes `laying` stop answering. The test winds first and reads
once, the way the building does, and it found this by failing with a
step of exactly the whole travel.
