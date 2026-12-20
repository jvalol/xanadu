# 0323 The rail comes out to the parapet

**Status:** superseded on 2026-12-20, the same day, by [0326](0326-the-rail-turns-the-corner.md), which took the flare out again and painted the landing's parapet in the rail's own colour instead. Jake, looking at what is written below once it was standing: *they swing out to the sides, I'm not familiar with that style of architecture.* The five tests cited here went out with the geometry. What the flare was reaching for was real and 0326 answers it; kept in the numbering because the reach was the wrong way to answer it and that is worth having written down.
**Date:** 2026-12-20

## Goal

Make the bridge arrive at the landing, rather than stopping near it.

## What Jake asked for

2026-12-20, standing at the head at three spans: *the rails don't seem to
line up with the platform.*

They do not. The deck is `WIDE` across and the landing is `LANDING_WIDE`,
and each carries its own rail at its own edge:

- the deck's kerb stands at `WIDE * 0.5 - KERB_THICK * 0.5`, which is 2.75
  from the middle of the road, and is `KERB_UP` high, which is 0.52;
- the landing's parapet stands at `LANDING_WIDE * 0.5 - RAIL_THICK * 0.5`,
  which is 4.83, and is `RAIL_UP` high, which is 0.62.

So two lines run at each other, 2.08 apart and a tenth of a metre out of
step, and neither of them ends anywhere: the kerb stops at the head of the
deck and the parapet runs on past it, lapping `TREAD` east over the deck.
What you see from the landing is four stumps.

Asked which way it should give, he picked the flare: *flare the kerbs out
to meet the parapet.*

## Behavior

The kerb does not stop at the head. It carries on over the landing for
`FLARED` metres and comes out onto the parapet's own line, taking its
thickness and its height with it, and the parapet begins where it lands.

**On the landing and not on the deck.** The splay has to happen somewhere
there is floor under it, and outside the kerb's own line there is none
until the slab: the deck is six across and the parapet's line is at 4.83,
so a flare over the last stretch of deck is two arms reaching out over
nothing. The slab laps `TREAD` east of the head, so the kerb's last half
metre already stands on it, and everything west of that is platform.

**A curve and not a taper.** The share flared is smoothstepped over the
`FLARED` metres, so the bar leaves the kerb's line tangent to it and
arrives on the parapet's line tangent to that. A straight taper is two
corners, and the corner at the parapet is the one you stand next to.

**Buried where it lands.** The bar runs on `FLARE_LAPS` past the join,
inset by `FLARE_SINKS` on every face, so its end cap and its last stretch
are inside the parapet's stone rather than against it. Two faces in one
plane is the fault this building has found eight times, and a cap meeting a
parapet flush is two of them.

**The parapet gives up its east end.** Its south and north runs now begin
at the join rather than at the slab's east edge, so the line you look along
is one line: rainbow kerb, flare, stone. The piers follow, since
`parapet_runs` is taken off `landing`, and the pier at the end of each run
now stands where the colour changes.

**So the ironwork begins there too**, and the first three metres of the
platform are edged by the kerb and not by a railing at a hand's height.
That is the deal and not an oversight: the whole deck you just walked is
edged by that same bar over a drop a hundred times this one, and the
railing is for the part of the landing you stand still on. The iron
starting where the bridge ends is what the pier at the join says.

**Two heights and not one.** `KERB_UP` and `RAIL_UP` stay as they are. They
are not the same measurement: one edges a road, the other guards a
twenty-six metre drop off a platform you stand on. The flare carries one
into the other over three metres, which is where a tenth of a metre belongs.

The colliders follow the drawing, as they do on the deck: the flare is
swept for looking at and stepped into boxes for walking into, because a
collider cannot tilt. The steps trace the bar's inner face at each step's
east end, so the stepping errs inboard and you are stopped a little short of
the stone rather than walking through it.

## Acceptance criteria

- The bar's section at the head is the deck's kerb, and at the join it is
  the landing's parapet: same middle, same thickness but for `FLARE_SINKS`,
  same height but for `FLARE_SINKS`. —
  `bridge::tests::the_bar_comes_out_onto_the_parapets_line`
- The flare's last stretch and its end cap are inside the parapet's stone,
  with no face of either in one of its planes. —
  `bridge::tests::the_flare_ends_inside_the_parapet`
- The parapet's south and north runs begin where the flare lands and not at
  the slab's edge, at every stage of the climb. —
  `bridge::tests::the_parapet_begins_where_the_flare_lands`
- Nothing opens between the deck's kerb and the parapet: a body walking out
  of the lane at the head is stopped before the slab's edge, at every stage.
  — `bridge::tests::there_is_no_way_off_the_side_at_the_head`
- Every box of the flare's collider covers its own stretch of the bar that
  is drawn, so there is no stretch of rail you can walk through. —
  `bridge::tests::the_flares_boxes_cover_the_bar`

### Verified by hand

- The junction reads as one line from the landing. — stand at the head at
  three spans and look back down the deck.
- The flare reads as a mouth and not a kink. — look down on the landing from
  above at three spans and at six.

## Out of scope

**The deck does not widen.** A road that spreads into its abutment is a
bigger change than this and would move every tread, every collider and the
rainbow's own mapping.

**The clouds behind the rails.** Jake named them in the same breath and they
are a different thing: blitzkit spec 0152, unbuilt.

**A railing that follows the flare.** The balusters are laid out along
straight runs between piers. Bending that round a curve is a bigger change
than this and is not what the flare is short of.
