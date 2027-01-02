# 0430 The deck comes in flat at every head

**Status:** implemented
**Date:** 2027-01-02

## Goal

Make the deck arrive nearly level at the head of the work, so the landing
you stand on has a road running away from it instead of a drop behind its
lip.

## What Jake saw

Standing on the waystation's landing at four spans, looking back the way
he came:

*from here i don't see a bridge, just a ledge.*

And then what he expected:

*i expected an s-curve, so that from my last screenshot i can see i'm
about to walk on to something from the top.*

Spec 0425 filed this as the price of a deck that holds still, and named
the lever: *if it reads badly enough to want fixing, the lever is
`LEVELS_AT` or the run, not the shape.* It reads badly enough.

## What was tried first and is wrong

A brow: the last two hundred metres of the laid deck running its slope
off to nothing. It renders well. It is wrong because a brow travels. A
point of the field under the brow stands lower than the finished curve,
and the span after that carries the brow past it and puts it back on the
curve, which is the deck moving under you that 0425 exists to stop.
`bridge::tests::a_span_you_have_laid_never_moves_again` caught it at
0.2 m a hundred and thirty-eight metres out, and it is hundreds of metres
further along.

## Behavior

The curve is untouched. What changes is the rate the run is read at.

`unit(along)` now reads the easing at `landings(along)` rather than at
`along`, where `landings` takes a sine off the share with a whole number
of turns in the run:

    landings(along) = along - LEVELS_EACH * held(along) * sin(turns * along) / turns
    turns = TAU * SPANS

Because the sine has `SPANS` whole turns in it, it is nought at every
`k / SPANS`, which is every head. So **the run reads exactly `k / SPANS`
at span `k`'s head**: every head stands at the height it always did, the
finished bridge arrives at Valhalla where it always did, and no point of
the deck can move when the next span goes out. There is still one shape,
which is 0425's whole point, and the warp cannot reach a head to move it.

Where the sine is not nought the rate is: a bit over half at each head
and nearly one and a half between them. The head comes in at 13, 45, 63,
64, 23 and 0 degrees by span, against 23, 61, 74, 75, 37 and 0 before.

**Held off the foot.** The warp runs the share slowest where it flattens,
and without a guard the first place it flattens is nought, so the bridge
left the field at a thirtieth of its old rate and lay along the ground.
The bank, the kerb and the rail all measure themselves against where the
deck clears your head and all three fell over. `held` ramps the warp in
over the first span: nought at the foot, whole by the first head. A head
is where the sine is nought anyway, so scaling the warp cannot move one.

**The inverse and the slope turn round with it.** `along_at` solves the
curve for a height and then walks the warp back off the answer;  `pitch`
reads the curve's slope at `landings(along)` and multiplies by the rate
the landings run at. Each of those was a second copy of the curve's
shape, and changing one of the three was four failing tests: the bank's
two ends, the rail's run-out, the kerb's frames and every billow are read
through the inverse, and eleven metres short of the third head the
unwarped slope said seventy-four degrees where the deck the mesh draws is
at ten.

## Why 0.45, which is not very much

The warp costs the arc its line. A curve flattened at six heads is
steeper between them, and seen from the field that reads as a scalloped
cable rather than one arch. Four amounts were rendered side by side, from
beside the arc and from Jake's own camera on the landing at four spans.

| `LEVELS_EACH` | from the landing | from the field |
| --- | --- | --- |
| 0 | grey slab and the world two kilometres under it | one clean arch |
| 0.45 | the deck runs away from the lip with its kerbs | still one line |
| 0.75 | the deck fills the frame | visibly scalloped |
| 0.97 | a wall of colour you cannot read as a road | a staircase |

0.45 is the only one of the four that is right in both pictures.

The difference between 64 degrees and 75 sounds small and is not: at 75
the deck drops behind the landing's own edge and the slab hides it, and
at 64 it clears the edge.

## What it costs

The arc leaves its old line by at most 71 metres in 2600 of rise, and the
steepest part mid-span goes from 79 degrees to 80, on deck that is ridden
rather than walked.

The ride up got quicker without a word about the ride changing. Its two
eased ends are a share of the run, and a nearly level head covers its
share in fewer metres, so the whole climb fell from 14.73 seconds to
13.38. `RIDE_TAKES` goes from ten to eleven, which puts it at 14.67.

## Acceptance criteria

- The run reads exactly `k / SPANS` at span `k`'s head, so no head moves.
  — `bridge::tests::the_flattening_never_moves_a_head`
- The deck comes into every head under seventy degrees, which the plain
  curve fails. — `bridge::tests::the_deck_comes_in_flatter_at_every_head`
- A point of the field the deck already passes over is still at the same
  height after the next span goes out. —
  `bridge::tests::a_span_you_have_laid_never_moves_again`
- The deck still eases out of the field and levels off at the top. —
  `bridge::tests::it_rises_out_of_the_field_and_levels_off`
- The bank still begins and ends at the two heights it is for, read back
  through the inverse. —
  `bridge::tests::the_bank_runs_out_where_the_deck_clears_your_head`
- The rail still melts into the ground where the deck does. —
  `bridge::tests::the_rail_melts_into_the_ground`
- The kerb is still a solid bar whose faces point out, along, up or down
  in the deck's own frame. —
  `bridge::tests::the_kerb_is_a_solid_bar_and_not_a_shell`
- The cloud that stands where the deck is still finds it. —
  `bridge::tests::billows_stand_where_the_deck_is`
- The whole climb still takes between thirteen and seventeen seconds. —
  `bridge::tests::the_ride_takes_the_time_it_says`

### Verified by hand

- The landing at four spans, which is the picture this is for. Run
  `./target/release/xanadu --go waystation --spans 4` and look back east
  down the deck.

## Out of scope

**The scallop.** 71 metres of it is under what the eye picks out from the
field at this distance, and the four-way look above is the whole of the
evidence for that. If it ever reads, the lever is `LEVELS_EACH` down, not
a second shape.

**The mesh's own resolution.** `stations_along` picks its cut points by
how far the chord leaves the curve, which guarantees position and says
nothing about direction. The warp swings the direction six times over the
run, and at 0.45 nothing on the bar misses an axis; at 0.97 the kerb's
frames came out ten degrees off at two stations either side of the third
head. If the warp is ever turned up, that is the thing that breaks next.
