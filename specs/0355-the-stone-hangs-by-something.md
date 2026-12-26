# 0355 The stone hangs by something

**Status:** implemented
**Date:** 2026-12-25

## Goal

Jake, off the list of what spec 0353 left undone: *give the stone a hook and
strop.*

## What was wrong

The fall was a rope that stopped where the stone started. Nothing held the
stone: a line touched a box, and the two went up and down together because the
arithmetic said so rather than because anything joined them.

Everything else on the landing had been given what it is made of by specs 0353
and 0354. This was the last part that had not.

## Behavior

**A block, a hook and a two-legged strop.** The fall ends in an iron block.
Under the block hangs a hook, three short irons: the shank, the bend, and the
point turning back up, which is the shape that says hook at the one distance
anybody sees it from. The strop's bight sits in the bend, and a leg runs from
it to each end of the stone.

**The strop passes outside the ends and under.** A leg that stopped on the
stone's top would be a rope lying on it, which is not a thing holding another
thing up. The legs run to the bottom corners, a finger's width clear of the
end faces, so the rope is beside the stone and not in its plane.

**The fall pays out to the block and no further.** `RIGGED` is how much of the
drop is rigging rather than rope, and `slung` ends the fall that far above the
stone, so the block's top and the rope's bottom are one line at every stage of
a lay.

**Taken off the stone's own box and nothing else.** Where the stone is is a
question `slung` answers, and it answers it differently on every frame of a
span going out. Asked a second time in `rigging`, the hook would hold a stone
that is no longer there.

## Acceptance criteria

- The strop reaches under the stone and passes outside its ends.
  `bridge::tests::the_strop_goes_under_the_stone`
- No iron of the rigging is inside the stone, and the fall ends where the
  block begins. `bridge::tests::no_iron_of_the_rigging_is_in_the_stone`

## What this does not do

**The stone is still a box.** A cut stone with an arris and a lewis hole is a
separate piece of work, and the sling is what says the thing is being lifted.

**Nothing swings.** The stone hangs plumb under the jib and goes straight down
when a span is laid. A stone that swung as the crane took the load would want a
pendulum and a reason to stop, and the lay is six seconds long.
