# 0316 The bridge grows into its own shape

**Status:** implemented
**Date:** 2026-12-19

## Goal

Make the deck a whole arc at every stage of the work rather than the
finished curve stopped early, so the head of the work is always a top you
can stand on and see from.

## What Jake saw

2026-12-19, standing on the head of the work at 264 metres: *the top of
the curve reads like the edge of a black diamond ski slope, you can't even
tell it's there till you look down off the edge.*

Measured at his exact position. The head at 264 metres is 385 metres out
along the run, and the deck immediately below the lip stood at **64.7
degrees**, with a level landing seven metres deep on top of it. Rendered
from his pose with the pitch brought up to a walking angle, the bridge is
not in the frame at all: the whole of it is more than fifty degrees below
the eye.

The finished crest did the same in miniature. Level at 1032 metres out,
36 degrees twenty-four metres back from the lip, 64 degrees seventy-two
metres back.

Then his picture of the fix: *I'm picturing a gently slope down, like
there is a gentle slope up. And while we're at it, the dimensions of the
bridge will have to be variable based on how far it is to completion.*

## What is not the fix

**Lengthening the run.** Measured: at 1800 metres the steepest part is 73
degrees, at 2400 it is 68, at 4000 it is still 56. To bring this to
anything anybody would call a slope the run has to reach about six and a
half kilometres, because the rise is 2600 and Valhalla is what put it
there. The arc that reads from the ground is the same arc that does this,
and spec 0296 already settled that the deck is ridden rather than walked.

## Behavior

`grown(far)` says how far out the arc reaches and how high it gets.
`unit(along)` is the shape on its own, nought at the foot and one at the
head. `high` is the two multiplied.

So `along` is a share of the arc that stands rather than a share of the
finished run, and every head is a top: the deck eases flat at `LEVELS_AT`
of whatever arc it currently is, the way the finished one always has.

**The run scales with how far it has come and the rise follows the
finished curve.** The head always sits exactly where the finished bridge
will pass through that place, and the arc that gets it there is a whole
arc rather than a stump.

| spans | run | rise | steepest |
| --- | --- | --- | --- |
| 1 | 200 | 33 | 21° |
| 2 | 400 | 297 | 60° |
| 3 | 600 | 976 | 75° |
| 4 | 800 | 1945 | 80° |
| 5 | 1000 | 2585 | 81° |
| 6 | 1200 | 2600 | 79° |

Jake picked this over scaling rise and run together, which holds the shape
at 78.7 degrees throughout: *as the bridge extends it goes from a bare
whisper of a bridge to something dramatic, instead of linearly growing
it.*

**It costs the middle of the build.** Reaching the finished height over a
short run is steeper than reaching it over the whole one, so four and five
spans in the climb is steeper than the finished bridge and then eases
back. The work is hardest two thirds of the way through rather than at the
end of it. That is the price of the whisper, and it is paid on a deck that
is ridden.

**At six spans nothing has moved.** `grown(1.0)` is `(RUN, RISE)` exactly,
so every picture of the finished bridge is the picture it was.

## What had to learn how far the work has come

The deck's curve did not know. Twenty-odd functions did: the ride, the
pace, the treads, the kerb and its skirt and where it starts, the bank and
its runs and spread and rim, the abutment, the inverse curve `along_at`,
and the deck mesh's own cross-section. About eighty call sites.

**The colliders were stepping in the wrong units.** `treads` and `kerbs`
walked the run in shares of `RUN` and stopped at the reach, which was
right while the reach was a cut through a longer curve. On a two-span
bridge that put the boxes that hold you up over the first thirty-three
metres of a four-hundred metre deck and left the rest as deck you fall
through. The length of a tread is a length, so it is now stepped in metres
of the arc's own run, and both lists cover the whole of `along`.

**And so was the ride.** The same mistake twice more, in the two places
that read `along` against `far` rather than against one. The winding ran
`ramp(far - along)`, so on a one-span bridge everything past a sixth of
the deck got a negative and sat at `SLOWEST`: five sixths of the climb at
two and a half metres a second while a body runs at nine. The handover at
the head asked `next >= far`, so every frame past that same sixth answered
with the head. Going up, that is the ride racing you to the top the moment
you step on. Coming down, it is the deck putting you back on the landing
every frame, which is a way up with no way off it.

Both now read one, which is where the head is at every stage. The ride
takes between twelve and thirteen and a half seconds up or down at one
span and at six, which is what `RIDE_TAKES` asks for and what the
finished bridge always did.

**The pace has a floor under it**, because the pace comes off the length
of the arc that stands and a one-span deck is a sixth of the finished
one's. Wound down at its ends that is slower than walking, so the ride is
never slower than `walk::FASTEST`. On the finished deck the eased ends are
thirty-seven metres a second and the floor is never reached, which its
test holds as well.

## Seeing a stage

`--spans <one to six>` opens with the bridge standing at that many spans
and the rooms that paid for them answered, because every stage is a
different bridge now and the only way to look at one was to play up to it.

**It keeps nothing.** A flag for looking at a stage that wrote that stage
over the bridge you had built would cost you the walk you took to build
it, so it is a diagnostic beside `--pose` and `--fly`: it reads nothing
from the save and writes nothing to it. `--forget` saves as it goes
because starting again is what that one is for.

## Acceptance criteria

- The deck is level at its own head at every stage, not only the last. —
  `bridge::tests::it_rises_out_of_the_field_and_levels_off`
- What holds you up covers the whole of the arc that stands. —
  `tests::you_cannot_walk_onto_a_span_that_is_still_coming`
- The ride carries a body at the middle of a five-sixths bridge, which is
  a different place in the world from the middle of the finished one. —
  `bridge::tests::the_deck_carries_you_along_and_nothing_else_does`
- The ride lets go at the head of whatever arc stands, and nowhere short
  of it. — `bridge::tests::the_ride_sets_you_down_on_the_landing_at_the_head`
- The treads lie under the drawn deck at every stage. —
  `bridge::tests::the_treads_lie_under_the_drawn_deck`
- The ride carries you back down a bridge that is still growing, and all
  the way to its foot. —
  `bridge::tests::the_ride_carries_you_down_a_bridge_that_is_still_growing`
- It never carries you slower than your own feet. The floor that did
  this was replaced the same day by the blend in spec 0310, which holds
  the same promise without a number, so the criterion lives there now. —
  `bridge::tests::the_ride_starts_at_the_pace_you_came_on_at`

### Verified by hand

- `--spans 1` through `--spans 6`, walked and flown.

## Out of scope

**The stone descends as the bridge grows.** A complete arc reaching a
point on the finished curve bulges above that curve in between, so the
deck you have already laid sinks and stretches as the next span goes out.
Spec 0315 carries a body on the landing through it. It is a rainbow and it
grows like one.

**Struck by spec 0425 on 2027-01-01.** Jake, riding the head and looking
back down the work: *the bridge jumps while a section is being layed if i
turn around to look at it.* Measured, growing from four spans to five, the
deck over a point four hundred metres out moves two hundred and eighteen,
and the one over eight hundred moves four hundred and thirty-nine. The
deck is the finished curve as far as the work has reached now, and the
head is a cut face at three and four spans, which is this spec's own
fault paid the other way round. Everything else here stands: the table of
runs and rises is unchanged, because `grown` is unchanged and the head
has not moved.

**The middle of the build being steeper than the end of it**, which is the
cost named above and is Jake's call, not an oversight.

**The crest is still a crest.** You cannot see over a convex brow from
standing height on the level part, here or anywhere. What has changed is
that the brow is the arc's own top rather than a cut face with a slab on
it, so there is a top to arrive at and a gentle stretch to arrive along.
