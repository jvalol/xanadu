# 0204 Foam is not a sequence

**Status:** implemented
**Date:** 2026-12-08

## Goal

The foam on the hot tub reads as foam: rafts of white with ragged edges and
open water between them, rather than strings of beads.

## Why there is anything to fix

Jake, 2026-12-08, with a photograph of the tub: *this doesn't look like
foam.* What was on the water was strings of beads radiating out of a middle,
each string tapering smoothly from a big ball to a small one.

Both of those are one arithmetic fault. Spec 0200 placed each bubble off two
quasi-sequences: `((n + 1) * GOLDEN).fract()` for its size, its life and its
white, and `n * 2.399963` for its angle about its raft. Those cover a square
evenly and they do it by stepping, so they are only even along the step they
were built for, which is one.

Spec 0200 then gave each bubble a raft by `n % RAFTS`, so the bubbles of one
raft are nine apart. At that stride the golden angle is 2.7502 radians, which
is seven sixteenths of a turn: sixteen arms, exactly. And along one arm `n`
jumps by a hundred and forty four, which moves the seed by eight
thousandths, so the size crept from one bubble to the next and each arm came
out tapered.

Nothing in the numbers was wrong. The sequence was read at a stride it was
not built for, and a quasi-sequence read at a stride is a lattice.

## Behavior

**`spa::scattered` is an integer hash, PCG's**, and every draw comes off it:
where a bubble sits, how big it is, where in the pile it rides, and when in
its life it is. A hash has no step and so nothing to resonate with, and it
is what a scatter wants anyway, since foam clumps.

**Fifteen thousand bubbles and not four.** With the arms gone what was left
was separate balls floating on water with a gap round each, which is what a
glass of soda looks like from above. Foam is a mass, and a mass is the count
against the area it covers: nine rafts of this size are five square metres
and four thousand bubbles of this size cover one of them. Timed at the tub
with `--cost`, twice each and interleaved: work 6.52 and 6.52 against 7.60
and 8.06, GPU 6.63 and 6.26 against 6.97 and 6.85. About 1.3 ms of a frame
with ten to spare, and the draw count does not move, the engine drawing one
ball fifteen thousand times as one call.

**One scatter and not two.** A draft between the sequence and this gave each
bubble a knot and each knot a place in the raft, on the thought that foam is
bubbles stuck to each other. It is, and knots were the wrong way there: a
hundred and forty knots is a hundred and forty places, and the raft went from
a mass to a tray of popcorn with water round every lump.

**The pile is packed at the bottom** and the bubbles are pulled a little
towards the middle of their raft. Spread evenly through its depth, a pile a
fifth of a metre deep is six layers of bubble thinned to a sixth each, which
from above is a scatter again: the deeper the pile the worse it read, which
is the opposite of what a pile should do. Foam is a crust on the water with a
mound standing out of it.

**The mound is narrower than a raft.** `HEAP_WIDE` was 0.55 against a raft
of 0.42, so a raft was smaller than the mound it sat in and every bubble in
it was over the jet. That is spec 0200's own fault one size down, and the
test that holds the pile found nowhere flat to read it against.

## Acceptance criteria

- Nothing in the scatter falls into step, at any stride, where the sequence it replaced does — `spa::tests::the_scatter_has_no_stride_that_falls_into_step`
- The foam is a mass and not a scatter — `spa::tests::the_crust_covers_much_of_the_tub_and_not_all_of_it`, which replaced this spec's `the_foam_is_bubbles_stuck_to_each_other` when spec 0205 made the crust the mass and left the bubbles as its grain.
- The foam still piles where the air comes up — `spa::tests::the_foam_heaps_where_the_air_comes_up`
- No bubble hangs over the side — `spa::tests::no_foam_hangs_over_the_tub`

## Out of scope

**Every other quasi-sequence in this building.** `ONE` and `TWO`, the
plastic number's pair, still place the rafts when there are no jets, and
nothing else was audited for the same fault. The test here holds the number
the foam is placed off and says nothing about the rest.

**What foam does.** It sits, it breathes with the jets and it goes round
slowly. It does not drift on a current, pile against the wall under one, or
get pushed by a body walking through it.

**The pool**, which has no foam and wants none.
