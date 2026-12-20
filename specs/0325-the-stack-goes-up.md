# 0325 The stack goes up

**Status:** superseded on 2026-12-20, within the hour, by [0326](0326-the-rail-turns-the-corner.md). The blocks were stacked to get them out of spec 0323's flare and the flare is gone, so the row along the landing is back and the test cited below went with the column. The reading of the yard holds: three blocks lying down are 4.88 m of the 5.5 there is, and anything else that wants that strip will find it taken.
**Date:** 2026-12-20

## Goal

Keep the blocks waiting to be laid out of the rail, on a landing that
cannot hold both of them lying down.

## What Jake asked for

2026-12-20, looking straight down at the head: *they don't line up, and
the right one goes through the boxes.* The right one did. The two flares
are the same curve mirrored to within a float, and what made one of them
read as a different shape was a stack of stone drawn through the middle
of it.

## Why it happened

The yard was already full. Spec 0313 put a gantry two metres in from the
landing's west edge and the waiting blocks in a row behind it, back
against the north parapet, because the lane you walk up has the middle
and the parapet was the only edge free. Three blocks 1.4 m long and 0.34
apart is 4.88 m of the 5.5 between the gantry's post and the brink, so
the row ran the whole yard and overhung the last two centimetres of it.

Spec 0323 then carried the kerb out onto that parapet's line over the
east 3.4 m. Two things wanted one strip and the rail was drawn second.

## Behavior

One block to a course, stacked. `UNLAID_COURSE` replaces
`UNLAID_APART`: the block's whole height less what its road floats by, so
each one comes down onto the kerbs of the one below rather than onto
their tops, which is two faces in one plane and is the fault this
building has hit eight times.

**Where it stands does not change.** Still 0.6 m east of the gantry's
post, still back against the north parapet, still out of the lane. What
changes is that it is 1.4 m long instead of 4.88, which puts its east
face 3.0 m short of the head and clear of everything the flare does.

**It reads as how much is left.** A row got shorter sideways as you laid
spans and a pile gets shorter the way a pile does. Five waiting is 3.7 m
of stone beside a crane 5.5 m tall; one waiting is a block on the floor.

## What this is instead of

**A longer landing.** Eleven metres holds the crane, the blocks lying
down and the flare with room over. It also puts the watchman out of
`room::REACH` of the deck's last tread, and spec 0058 is that looking at
him is how he asks. Seven is held by the arrival, not by the yard.

**The blocks in from the parapet.** A 2.6 m block clear of both the lane
and the kerb's own line does not fit between them; it closes the way up,
which `the_way_up_the_landing_is_clear_of_the_work` holds at three
metres.

## Acceptance criteria

- No block waiting to be laid stands in any bar of the rail, at every
  stage of the climb. —
  `bridge::tests::nothing_waiting_to_be_laid_stands_in_the_rail`
- The way up the landing is still clear of the work. —
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`
- There is still no way off the side at the head. —
  `bridge::tests::there_is_no_way_off_the_side_at_the_head`
- Every span is still somewhere. — `bridge::tests::every_span_is_somewhere`

### Verified by hand

- The two flares read as one pair from above, with nothing through
  either. — `./stand --spans 3`, fly over the head and look down.

## Out of scope

**The gantry and the slung stone**, which stand west of the flare's reach
and were never in it.

**A shorter flare.** Three metres is spec 0323's and the stack reached
the brink, so no length of flare cleared it.
