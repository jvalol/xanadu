# 0425 A span you have laid never moves again

**Status:** implemented
**Date:** 2027-01-01

## Goal

Make the deck the finished curve as far as the work has reached, so that
laying the next span adds to the bridge instead of reshaping the whole of
it.

## What Jake saw

*The bridge jumps while a section is being layed if i turn around to look
at it.*

Riding the head, nothing is wrong with where you are. Measured over a
whole lay at sixty frames a second, neither the body nor the eye slips
more than a millimetre and a half a frame against the head, turning or
not, and the deck's far end advances smoothly at three quarters of a
metre a frame.
What moves is the bridge.

Spec 0316 made the part-built deck a whole arc scaled to its current size,
`grown(far).1 * unit(along)`, so `along` was a share of the arc that
stands. A share of a thing that is growing is a place that is moving.
Growing from four spans to five:

| a fixed point, metres out | deck before | deck after | moved |
| --- | --- | --- | --- |
| 237 | 91 | 60 | 31 |
| 437 | 731 | 513 | 218 |
| 637 | 1766 | 1543 | 223 |
| 797 | 1945 | 2385 | 439 |

and the middle of the deck travels up to 1.27 metres in a single frame at
sixty. Spec 0316 knew and filed it: *the deck you have already laid sinks
and stretches as the next span goes out. It is a rainbow and it grows like
one.* Jake, standing on it: no.

## Behavior

`high(along, far)` is `RISE * unit(along * far)`. A share `along` of the
laid run is a share `along * far` of the finished one, and the shape is
read there. `pitch` is its slope read at the same place, which drops
`far` out of the arithmetic entirely: the deck at a point of the field
lies at one angle for ever.

**`along_at` turns round with it**, or it is not the inverse. It solves
the finished shape for a share of the finished run and then divides by
the reach. The comment over it has said since 2026-12-17 that a curve and
its inverse are one thing written twice; it was right again.

**The head has not moved.** `high(1.0, far)` is `RISE * unit(far)`, which
is `grown(far).1`, which is where the head has always been. So the crane,
the landing, the abutment, the ride's handover and every picture of the
finished bridge are untouched by this, and what changed is only the shape
in between.

## What it costs, which is spec 0316's whole reason

The head is no longer a top. The finished curve eases level at
`LEVELS_AT`, which is 0.86 of the finished run, so a bridge cut short of
that is cut where it is still climbing:

| spans | run | head rise | head angle, 0316 | head angle, now |
| --- | --- | --- | --- | --- |
| 1 | 200 | 33 | 0° | 28° |
| 2 | 400 | 297 | 0° | 66° |
| 3 | 600 | 976 | 0° | 77° |
| 4 | 800 | 1945 | 0° | 78° |
| 5 | 1000 | 2585 | 0° | 44° |
| 6 | 1200 | 2600 | 0° | 0° |

Seventy-eight degrees with a level landing slab seven metres deep on top
of it is, to the eye, the thing Jake read off the head on 2026-12-19:
*the top of the curve reads like the edge of a black diamond ski slope,
you can't even tell it's there till you look down off the edge.* That
fault is back, in the middle of the build rather than at every stage of
it, and it is the price of a deck that holds still.

**There is no third shape.** Easing the cut end to level means the head
sits below the finished curve and the deck has to rise to meet it later,
which is the same movement in a smaller place; holding the laid part
still while the part ahead is a whole arc is two accounts of one curve,
which is the drift this building keeps finding. Either the laid part
moves or the head is not level, and this is Jake's call between them.

## Acceptance criteria

- A point of the field the deck already passes over is at the same height
  after the next span goes out. —
  `bridge::tests::a_span_you_have_laid_never_moves_again`
- And at the same angle, which is what the treads and the rail's
  cross-section are built on. —
  `bridge::tests::the_deck_lies_at_one_angle_wherever_the_work_has_got_to`
- The deck still eases out of the field and levels off at the top of the
  finished bridge. —
  `bridge::tests::it_rises_out_of_the_field_and_levels_off`
- What holds you up still lies under what is drawn, at every stage. —
  `bridge::tests::the_treads_lie_under_the_drawn_deck`
- The bank still begins and ends at the two heights it is for, which are
  read back through the inverse. —
  `bridge::tests::the_bank_runs_out_where_the_deck_clears_your_head`
- The cloud that stands where the deck is still finds it. —
  `bridge::tests::billows_stand_where_the_deck_is`

### Verified by hand

- The head at four spans, which is the cost above. Run
  `./target/release/xanadu --spans 4 --go bridge` and ride up.

## Out of scope

**The head being a cut face at three and four spans.** Named above, and
Jake's call rather than an oversight. If it reads badly enough to want
fixing, the lever is `LEVELS_AT` or the run, not the shape.

**Answered, by a third lever.** Spec 0430, the same day: it read badly
enough. The shape is still one shape and still untouched, and what
changed is the rate the run is read at, which is nought at every head
and so cannot move one. The head angles in the table above are 13, 45,
63, 64, 23 and 0 now.

**The deck's stations still being re-cut every frame while a span winds
out.** `stations_along` walks the curve by its bend, so as the reach
moves the cut points slide along the deck by metres, and by thirty-five
in the frame where the count changes. The drawn surface stays within
`DRAWN_WITHIN` of the curve throughout and the texture is mapped from
world position, so nothing of it is on screen; it is written down here
because it was measured while looking for this fault and is the obvious
next suspect if anything like it comes back.
