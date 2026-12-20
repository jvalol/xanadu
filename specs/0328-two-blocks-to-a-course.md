# 0328 Two blocks to a course

**Status:** implemented
**Date:** 2026-12-20

## Goal

Stack the waiting blocks in a yard they fit in.

## What Jake asked for

2026-12-20, standing on the landing beside the stack at three spans:
*there's some oddness here.*

What he was looking at was a wedge of the landing's parapet crossing a
block at an angle and ending inside it.

## Why it happened

The blocks were laid three to a course. A block is `SLUNG.x` long and
they stand `UNLAID_APART` apart, so a course of three is 4.88 m. The yard
is the strip between the gantry's post and the head of the deck, which is
5.5, and the course starts 0.6 clear of the post: the third block
therefore ended 0.48 m **past** `head.x`, hanging over the head of the
work.

That overhang was always wrong and nothing stood there to show it until
spec 0327 put a return across the corner. Now the third block of every
course held two bars at once, the return and the deck's own kerb, and
from the ground the parapet read as a slab driven through a stone.

Spec 0325 moved the stack to one block a course for a different reason
and was reverted with spec 0323's flare. The measurement in it was right
and the cause named in it was not: the yard is too short for a row of
three whether or not anything else is standing in it.

## Behavior

**Two to a course**, which is 3.14 m and ends at `head.x - 1.26`.

**And the setback is `UNLAID_APART` and not half a step.** Each course
sits a hand's width east of the one below, the way a stack of anything
heavy is left. Half a step accumulates: at five waiting there are three
courses, and half a step a course puts the top one back over the head.

**Where the stack stands does not change.** Still back against the north
parapet, out of the lane you walk up, and clear of the gantry's post.

## Acceptance criteria

- nothing waiting stands in the landing's rail or the deck's kerb, at
  every length — `bridge::tests::nothing_waiting_to_be_laid_stands_in_a_rail`
- and all of it stands on the slab —
  `bridge::tests::nothing_waiting_to_be_laid_hangs_off_the_landing`
- the way up the landing is still clear of the work —
  `bridge::tests::the_way_up_the_landing_is_clear_of_the_work`

Verified by hand: rendered at three spans from where Jake was standing
and from directly above the head. The parapet runs past the stack
instead of through it.

## Out of scope

**What a block says about the room it is waiting for.** Each one carries
a full `rainbow` across its top with the room's own colour in two strips
at the edges, 0.22 m of a 2.6 m block, so three blocks in a row are three
identical rainbows. Jake, in the same breath as the above: *i still feel
like those blocks could have more obvious clues other than color.* He is
right and it is a bigger question than this.
