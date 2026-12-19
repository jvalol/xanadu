# 0310 The ride is wound on and off

**Status:** implemented
**Date:** 2026-12-19

## Goal

Make being carried up Bifröst feel like being carried rather than being
fired. The ride had one speed and no shape: you were at it on the frame
your foot touched the first tread, and off it just as abruptly at the
head.

## Why there is anything to fix

Jake, 2026-12-19, having ridden the deck: *the velocity up the bridge
starts a lot sooner than i expected, and is too fast in general, a more
gentle slope in to the velocity increase as well as out would make
sense.*

Both halves of that are measurements.

**Starts sooner.** `steps_along` is `ride_pace() * dt / (RUN * leaning)`,
a flat rate. Nothing multiplied it, so the ride was at full pace on its
first frame. Off his own play log the deck took him from the foot to the
head of the work, four hundred metres of run and two hundred and
ninety-seven of rise, in 1.17 seconds.

**Too fast.** `RIDE_TAKES` was 6 seconds and `deck_long` is 3119 metres,
so the pace was **520 metres a second**.

## Behavior

`eases(along, far)` is a smoothstep wound on over the first `EASES_OVER`
of the run and off again into the head, floored at `SLOWEST`. `ride`
multiplies `steps_along` by it. `EASES_OVER` is 0.12 of the run, a
hundred and forty-four metres at either end, and `SLOWEST` is 0.12 of the
pace.

**Measured from the head of the work and not from the top.** A deck two
spans long is a short gentle ride rather than the first fifth of a long
fast one. Where the two ramps overlap, which they do at the lowest
reaches, the lower wins and the ride never reaches full pace, which is
the right answer for a deck with no middle to it.

**The floor is not nought.** The handover happens on the frame a step
would carry you past the head, and a rate falling to nought never takes
one.

`RIDE_TAKES` is 10 rather than 6, so the pace is 312 metres a second.
With the ramps the whole climb from the foot to the top measures 12.05
seconds. Those are deliberately two numbers: this one sets the pace and
the ramps cost what they cost, and a single number written down for the
trip goes quietly wrong whenever either moves.

Ridden at a reach of a third, holding W from the field: on the deck at
1.3 seconds, full pace by 3.0, winding off from 5.0, set down on the head
at 7.0. It was 1.17 seconds flat out before.

## Acceptance criteria

- The whole climb takes between 11 and 14 seconds: long enough that two
  and a half thousand metres cost something, short enough that it is not
  a chore. — `bridge::tests::the_ride_takes_the_time_it_says`
- A second off the mark, and a second into the head, each cover less than
  half the deck a second at the middle covers, in metres of deck rather
  than of run. — `bridge::tests::the_ride_is_wound_on_and_off_rather_than_switched`
- The winding never gives more than the pace nor less than `SLOWEST`. —
  `bridge::tests::the_ride_is_wound_on_and_off_rather_than_switched`

### Verified by hand

- Step onto the deck and hold W. It gathers rather than launches, and it
  sets you down rather than stopping you dead. — `./stand -28.70 -0.21
  23.30 1.34 -65.6 5.1 0.5 --walking`

## Out of scope

**The deck's own profile.** Jake in the same breath: *the bridge is
colored like a rainbow but not really shaped like one, it's more of an s
curve [...] it's an extremely sharp incline which reads well from the
ground but walking it feels weird.* He is right about the shape and
undecided about whether to change it, and this spec does not touch it.
The numbers for that conversation: `high` is a raised cosine held back by
`CLIMBS`, flat for its first tenth, **78.7 degrees at its steepest**,
which falls at a run of 0.603 and a height of 1569 metres, and flat again
from `LEVELS_AT`. A rainbow is an arc, steepest at the ends and flat over
the top, which is the opposite distribution. Spec 0297 is why the crest
is held back into the second half, so any change here has to answer it.

**The speed itself as a matter of taste.** 312 metres a second is a pick
and `RIDE_TAKES` is the one line that moves it.
