# 0309 The head of the work is a place

**Status:** implemented
**Date:** 2026-12-19

## Goal

The pace you walk at out of doors is the world's own size, per spec 0147,
and it comes back to your own near anything worth stopping at. The head of
the unfinished bridge is somewhere you are set down and expected to stand,
and it was not on that list.

## Why there is anything to fix

Jake, 2026-12-19: *the incomplete bridge still ends with me falling off.*

The third report of this and the first two were each a real fault with a
real fix. Spec 0117 on 2026-12-18 stopped the ride letting go into nine
hundred and seventy six metres of air. Spec 0117 as amended on 2026-12-19
built the landing at the head of the work, walled on three sides, so there
is something to arrive at. Both are in and both hold. He still went over
the side.

What the run says, read back frame by frame off `/tmp/xanadu.play`:

- The ride carries him up and hands him over exactly on the head, flat
  `-436.85, 297.00`, at a reach of a third.
- Four frames later, at a sixtieth each, he is at flat `-443.67` and
  falling. The landing's west edge is at `-443.85`.
- He covered the seven metres of slab in 67 milliseconds, moving
  **1.70 metres of deck a frame**.

A parapet half a metre thick cannot stop a body that moves three and a
half times its own thickness between one frame and the next, and no
thicker kerb would be an answer. **The fault is the pace, not the
parapet.**

`pace` multiplies by `stretched`, which is one indoors, one near anything
in `noticeable`, and up to `STRETCHES_MOST` out in the open. `noticeable`
named the bridge at both ends, *it is long enough that one is not the
other*. Laid a span at a time, the place you are set down at is neither:
at a reach of a third it is four hundred metres from the foot and eight
hundred from the top, against a `NOTICES` of 140 and a `NOTICES_OVER` of
200. Open country. He was moving at 112 metres a second on a slab ten
metres across.

**A number moved under a reason written down beside it, for the second
time on this bridge.** `stretched`'s own comment read *Bifröst's `RISE` is
26 metres and the hall at the end of it sits under that, so everything
this building has is inside the first 26 metres and nothing that walks or
climbs any of it reads a height at all.* Spec 0296 took the rise to 2600 a
fortnight ago. The sentence stayed true of the ground and stopped being
true of the bridge. Spec 0117's own note from 2026-12-18 says the same
thing in the same words: a decision is only as good as the numbers it was
taken at.

## Behavior

`noticeable` takes the deck's reach and carries an eighth point,
`bridge::head(reaches, far)`. `stretched` and `pace` thread the reach
through to it.

At a reach of one, `head` is `top` and the list is the one it was, so
nothing about the finished bridge changes.

At every reach short of one, the head of the work is a place your pace is
your own: `stretched` returns exactly 1.0 standing on it, and ramps back
out to the full stretch over `NOTICES` and `NOTICES_OVER` the way every
other noticeable thing does. The ride itself is untouched, since it owns
where you are and reads only the direction off the wish.

Replaying Jake's run with this in: the ride hands him over at 7.0 seconds
and he stands at the parapet from 7.5 to the end, instead of falling from
6.73 onwards.

## Acceptance criteria

- The head of the work is somewhere your pace is your own, at every reach
  the trail can produce. — `tests::the_head_of_the_work_is_somewhere_your_pace_is_your_own`
- The parapet at the head stops a walk, which it already did and still
  does. — `bridge::tests::the_head_of_the_work_stops_you_walking_off_it`

### Verified by hand

- Ride up an unfinished deck and keep pushing west. You stop at the
  parapet. — `./stand` from the field, run onto the deck, hold W.

## Out of scope

**Thicker colliders, or a sweep test in the walk.** A body moving 1.70
metres a frame passes through things, and that is true of anything the
stretch carries you past out in the open. Out there it costs nothing,
because there is nothing to walk into between the places the stretch
already slows you down for. This fixes the one place where the stretch had
you standing somewhere small; it does not make the walk continuous.

**What the arrival looks like.** You now stand on a grey slab with a
parapet and sky past it. Whether that reads as somewhere you have got to
is Jake's call and not a number.
