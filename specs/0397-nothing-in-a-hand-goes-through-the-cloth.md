# 0397 Nothing in a hand goes through the cloth

**Status:** implemented
**Date:** 2026-12-30

## Goal

Jake, on the steading: *do the carried loads too.*

Spec 0396 put the hand in the model and said in its own out-of-scope
that a pail, a log and a sack are drawn in the fist and none of them
was. The same fault one size up: a sack is 0.40 across where a hand is
0.085.

## Behavior

### A load is more balls on the same string

`Carried` is which way a thing hangs off the fist, how long it is and
how thick, and `Wearing` strings ten balls down it. Where it hangs from
is the fist that `Wearing` already works out for the hand, so that is
one account rather than two.

Measured with the load in the model and the lift still blind to it, the
cloth sits **180 millimetres inside a sack**.

### Gjallarhorn too, which is the same fault on the one cloaked figure

`Look::Carved` is the only look that carries the horn and the watchman
is the only figure with that look, and the watchman wears a cloak. The
horn is 0.70 long held, with a bell of 0.17.

It goes in as a straight line along the way it leaves the fist, where
the thing drawn curls away from there: the straight line reaches
further than the horn does, so cloth cut to clear the line clears the
horn.

### A load hangs by the world and the cloth is cut in the body

The draw hangs a load plumb and the cloak carries the body's lean, so
in the cloth's own terms a plumb load leans back by exactly what the
body leans forward. Somebody reaching over a pot leans 0.42.

**No test holds that term.** Taking it out leaves the clearance test
green at every lean `gesture` writes, because it tips the load *away*
from the cloth: ignoring it is wrong and never short. It is in because
it is where the load is.

### Nothing in an empty hand

A ball of no size is never the nearest thing to a stitch and never
lifts it, so an empty hand costs the arithmetic and not the cloth, and
`Wearing` stays one shape.

### And a seated figure has set it down

The draw puts a load on the floor beside anybody who sits, which is
what you do with a pail when you sit down. A thing on the floor is
nothing a cloak can reach, so it is left out of the model rather than
followed there.

## Acceptance criteria

- Nothing in a hand goes through the cloth, over every load and the
  horn, sixty builds, the range a shoulder is put at and the range a
  body leans: `people::tests::nothing_carried_goes_through_the_cloth`.
- No part of either arm or either hand does either, which is the test
  this one is cut from:
  `people::tests::no_arm_or_hand_goes_through_the_cloth`.
