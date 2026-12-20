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

`eases(along)` is a straight ramp wound on over the first `EASES_OVER`
of the run and off again into the head. `EASES_OVER` is 0.12 of the run,
a hundred and forty-four metres at either end.

`pace_at(along, far, own)` is what it winds: not a share of the deck's
pace but a share of the way from the pace you arrived with to the deck's,
so the ends of the ride are whatever your own feet were doing and nothing
happens at either of them.

**Measured from the head of the work and not from the top.** A deck two
spans long is a short gentle ride rather than the first fifth of a long
fast one. Where the two ramps overlap, which they do at the lowest
reaches, the lower wins and the ride never reaches full pace, which is
the right answer for a deck with no middle to it.

**A blend rather than a multiply, amended 2026-12-19.** It was a share
of the deck's own pace, floored at a `SLOWEST` of 0.12 so that the
winding down at the head still reached the handover and a short deck
could not crawl. Both of those were patches on the same hole: an end
that is a share of 312 metres a second is still 37, which is four times
a run. Jake, walking at the finished bridge: *walking to the bridge
speeds up quite a bit before it is even really reached.* At the foot the
deck is at the height of the grass and looks like nothing, and he was
crossing a step from his own pace to 37 on one frame.

Blended from your own pace, both patches go. The ride never gives less
than you brought, because it starts at exactly that; the handover is
always reached, because your own pace is never nought while you are
pushing; and `walk::FASTEST`, added as a floor earlier the same day, is
gone with them.

**And the ramp is straight, where it was a smoothstep.** The flat start
was there to keep the jolt out when the pace itself stepped at the ends.
With the blend the ends are continuous whatever shape the ramp is, and
the flat start only bought a long slow crawl: it spent the first metres
near walking pace and put six and a half seconds on a twelve second
climb, all of it at the two places you can see the ground. Straight, the
pickup is a steady push from the foot.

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
- The winding never gives more than the pace nor less than nought. —
  `bridge::tests::the_ride_is_wound_on_and_off_rather_than_switched`
- The ride takes you at the pace you arrived with at both ends, never
  slower than that anywhere, and half again as fast at its middle. —
  `bridge::tests::the_ride_starts_at_the_pace_you_came_on_at`
- The finished deck carries you faster in one frame than a running
  stride, and a one-span deck does not, which is why being carried and
  not how fast is what takes the footfalls off you. —
  `bridge::tests::the_deck_carries_you_faster_than_feet_can_keep_up`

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
