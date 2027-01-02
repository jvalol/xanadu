# 0427 The run is as long as it can be seen

**Status:** implemented
**Date:** 2027-01-01

## Goal

Take the bridge's run from twelve hundred metres to twenty-four hundred,
which is the longest it can be and still be the shaft you see from the
village, so that the head of the work is less of a cliff at every stage
of the build.

## What Jake saw

Riding to the head of a four-span bridge, 2027-01-01: *it's a ledge i
don't know what i'm walking towards. i should land on it, not climb onto
it.*

He was right about the number. Spec 0425 had just put the laid deck on
the finished curve, which is what makes the head of the work stand at
the angle the finished bridge has there rather than at nought, and at a
run of twelve hundred that angle is 77 and 78 degrees three and four
spans in. The whole climb tops out at 78.7.

## Why it was twelve hundred

The paragraph above `RUN` has said since it was written that the run
wants about twice the rise, and it was right at the rise it was written
for: 650 over 1200 puts the middle at 44.9 degrees. Valhalla went to
2600 on 2026-12-17 and the run did not follow. The comment stayed, the
number stayed, and the ratio it described quietly became one in two.

## What the length can be

Measured through `CLIMBS`, which the formula in that comment does not
carry, one in one wants a run of 6006. Six thousand cannot be had.

Rendered from the village at 1800, 2400, 3600 and 6000, finished: a
bright shaft, a thinner shaft, a faint line, and nothing at all. It is
not the haze. The deck, its soffit and both kerbs were added with
`add_airless_mesh`, the way Valhalla's own cube is for exactly this
reason, and the six-kilometre frame did not change by a pixel. It is
`camera.far`, which out of doors is `field::sees(at)` against what the
sky needs, and the head of a six-kilometre run stands 7.75 km from the
village camera.

So the rise over the run is pinned at both ends: the rise by where
Valhalla is, and the run by how far the field is drawn. Twenty-four
hundred is the far end of what is left.

## Behavior

`RUN` is 2400. Every other number on the bridge is written against it or
against the reach, so nothing else moved.

**The climb is 68.2 degrees at its steepest** and the heads one through
six spans in are 15, 49, 66, 67, 26 and 0. That is ten degrees off every
stage of the build.

**The ride up takes 14.73 seconds** where it took 12.05. The pace is the
deck's own length over `RIDE_TAKES`, so the middle of it is no slower;
what does not scale is the eased ends, which are a share of the run, and
a share of twice the run is twice the metres spent coming up to pace and
back down.

## What it does not fix

**Sixty-six degrees is still a ledge.** This is half the answer to what
Jake said and the smaller half. The other half is building the head into
somewhere you arrive rather than a slab you climb onto, which is its own
piece of work.

## Acceptance criteria

- The ride up takes the time the bridge says it will, at the length the
  bridge now is. — `bridge::tests::the_ride_takes_the_time_it_says`
- The rest of the arc still starts at the head and reaches Valhalla,
  measured from the foot rather than against a flat `x`, because at this
  length the globe's own bend across the run is metres. —
  `bridge::tests::the_rest_of_the_arc_runs_from_the_head_to_valhalla`
- A span you have laid still never moves. —
  `bridge::tests::a_span_you_have_laid_never_moves_again`

### Verified by hand

- Rendered finished from the village at each of 1800, 2400, 3600 and
  6000 and looked at side by side. 2400 is the last one that reads.
- The same four with the deck and kerbs drawn airless, which ruled the
  haze out.

## Out of scope

**Moving `camera.far`.** Drawing the field to eight kilometres would buy
a six-kilometre run and costs ground drawn and depth precision
everywhere else. It is a question about the field, not about the bridge,
and nobody has measured it.

**Valhalla's height.** 1300 over 2400 would put the worst head at 50
degrees and the brow at eighteen metres, which is the cheapest cure
there is, and it undoes a decision Jake made a fortnight ago.

## Second pass, 2027-01-01

Twenty-four hundred was measured against the wrong thing. Whether the
shaft can still be *seen* from the village is a weaker question than
whether it still reads as the promise you see from the first minute,
and the two part company well before the haze does.

Rendered finished from the village at 1200, 1500, 1800 and 2400: a
bright shaft that flares at the foot and ends inside the gold; a
thinner one that still ends in it; thinner again; and a pale thread
with four degrees of bridge standing over the top of the cloud.
`glory::tests::it_stands_over_the_top_of_the_arc` draws the line in the
same place — inside the gold to 1500, out by 0.6 degrees at 1800, 2.5
at 2100 and 4.3 at 2400 — and it was failing.

The cloud cannot be raised to meet it. Piling the gold two and a half
times higher moved its apparent top from 22.3 degrees to 24.2 and broke
a second test, because the bank stands round Valhalla and what crests
is eight hundred metres nearer than that. Widening its footprint from
twenty-four to fifty-four turns the test green and does not change the
render, which is gaming it.

So fifteen hundred: a quarter longer than the twelve hundred Jake asked
to grow, and the longest that keeps the view the bridge exists for. The
heads and the ride time in the table above are read at 2400 and no
longer hold.
