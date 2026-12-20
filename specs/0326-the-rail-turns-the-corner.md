# 0326 The rail turns the corner

**Status:** implemented
**Date:** 2026-12-20

## Goal

Make the deck's rail and the landing's parapet read as one rail, so
neither of them has to reach for the other.

## What Jake asked for

2026-12-20, looking down at the head of the bridge at three spans with
spec 0323's flare standing: *they swing out to the sides, I'm not familiar
with that style of architecture.*

He was right about what he was looking at. The flare took the kerb three
metres along the landing and 2.08 across it, thinning from 0.50 to 0.28 as
it went, and at that length and that taper a kerb stops being a kerb. It
read as a pair of buttresses sprung from under the deck, which is a thing
this building has no other example of and no reason for.

## Why it happened

Spec 0323 solved the right problem the wrong way round.

The problem is real and still is: the deck is `WIDE` across and carries
its rail at 2.75 from the middle of the road, the landing is
`LANDING_WIDE` and carries its parapet at 4.83, and the two lines run at
each other 2.08 apart. Jake saw that as *the rails don't seem to line up
with the platform.*

What 0323 read into that was a gap in the geometry, so it built something
to span the gap. What was actually missing was simpler. The kerb is lit at
`Look::kerb`, wears the span colours of spec 0118 and glows on its own
account per spec 0105. The landing's parapet was `aim::THRESHOLD_RAIL`,
which is 0.235 grey. They were the same height and the same job and two
entirely different things to look at, so the eye read them as unrelated,
and anything joining them had to be its own member doing its own work.

Paint them alike and there is nothing to join. The rail comes down the
deck, the floor widens, and the rail is further out because the floor is.
That is the whole of what a platform wider than its approach looks like,
and it needs no part.

## Behavior

**The two side parapets wear the rail's colour.** `bridge::rail_at_the_head`
gives the colour of the last span laid, which is the colour the kerb is
wearing where it arrives, and `draw_the_landing` paints the landing's
north and south runs with it. They take `bridge::kerb_glow` as well, or
after dark the deck's rail is lit and the platform's goes out at the
corner.

**The west run keeps the stone.** It is the way through to spec 0056's
Valhalla rather than an edge you are kept off, and it is the one side the
deck's rail never meets. `aim::THRESHOLD_RAIL`, as before.

**The slab keeps its own stone too.** `aim::THRESHOLD`. The floor is not
the rail.

**And the flare is gone.** `FLARED`, `FLARE_LAPS`, `FLARE_SINKS`,
`FLARE_STEPS`, `flared`, `bar` and `bar_faces` are out, the kerb stops
square at the head as it did before spec 0323, and the landing's side
runs go back to the full length of the slab. Spec 0325's stack of waiting
blocks went up a course only to get out of the flare's way, so it comes
back down into the row along the parapet that spec 0313 built.

**Off the trail and not off the strip.** `span_colours` writes a picture
the shader samples along the deck; `rail_at_the_head` hands one colour to
the CPU for a box. Two accounts of one list drift, so the test below holds
them to the same slot.

## Acceptance criteria

- the colour the landing's parapet is painted is the last pixel of the
  strip the deck's kerb is painted from, at every stage of the build —
  `bridge::tests::the_rail_at_the_head_is_the_last_span_laid`
- the kerb still ends where the deck ends, with a face on it —
  `bridge::tests::the_bar_is_capped_where_it_ends`
- and still runs the whole deck at every length —
  `bridge::tests::the_rail_runs_the_deck_at_every_stage`

Verified by hand: rendered at three spans from the standing place Jake
reported from, and from five and ten metres above the deck looking down at
the head. The rail comes down the deck, steps out at the landing and runs
on along it in the same colour, and there is nothing swinging out to
either side.

## Out of scope

**The step itself.** The kerb's line and the parapet's line are still 2.08
apart and still meet at a corner rather than a curve. That is what a
platform wider than its road is, and painting them alike is what makes it
read as one. If it ever wants softening, the thing to soften is the
landing's own plan rather than to grow a part off the deck.

**The ironwork on the side runs.** The piers and iron of spec 0059 stand
on the west parapet only, and still do. Whether the rail's colour wants
balusters over it is a question for when the landing is finished rather
than one this answers.
