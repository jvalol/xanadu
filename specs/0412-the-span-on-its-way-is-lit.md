# 0412 The span on its way is lit

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, off a clip of the whole climb: *the gantry laying the next piece
could be more clear in the transition between pieces. The final one
delivering the user to Valhalla is great, the ones between need a little
more clarity as to what is happening.*

His own answer, over four tries at it: *a rainbow bridge that grows with
sparkles on the far edge, not huge colored blocks. Tiny, as detailed as
the clouds in the sky. A rainbow bridge that magically extends from where
it started to where it lands, like in a fantasy book or movie.*

## Behavior

The last span reads because arriving somewhere is its own event. The five
before it are six seconds of deck winding out of a cut end, and from the
deck the only thing that moves is the far edge of a road you are standing
on, which is the one direction you cannot see it move from.

So while a span is winding out, the deck's working edge wears weather of
its own: a patch of cloud `PUFF_WIDE` metres across, hung on the head,
lighting itself.

**A cloud, because nothing else in this engine keeps that grain at a
distance.** Four mechanisms were built and three of them are why this one
is. Objects in the air, whatever their size, are blocks: readable at ten
metres, confetti at a hundred, gone at five hundred, and Jake called them
huge colored blocks from the deck. A ghost of the arc the bridge is
growing into is invisible from the deck, because it lies along your line
of sight. Lifting the deck's own glow reads everywhere but says nothing
about where the road is going. The fourth was the obvious one, a band of
tiny specks cut out of a picture and laid along the far edge, and it drew
nothing at all past about fifty metres: a speck a texel wide is averaged
with its neighbours at every halving, so by the third mip its alpha is
under the cutout and the whole band disappears. That is a hard limit on
sparkle made from a texture. The clouds Jake was comparing it to hold
their grain because they are marched through per pixel rather than drawn,
which is the whole of why this is one.

**It takes its shape from the same volume the weather does**, at
`PUFF_GRAIN` metres a turn against the sky's hundreds, so the glitter and
the clouds over it are one noise at two scales.

**It is its own light.** `sunward` of nought means the march toward the
sun is not walked and `sunlit` is the whole of its colour, per engine spec
0157, so the edge glitters at any hour rather than going out at dusk with
everything else. Valhalla's gold is the same choice and xanadu's spec 0298
is the argument for it.

**One colour at a time, turning through the road's own seven.** A cloud
takes a single colour and the bridge is a rainbow, so the colour walks
`spectrum` at `PUFF_TURNS` of a turn a second. That is how one colour says
rainbow.

**Ahead of the work rather than over it.** Jake, on seeing the patch
centred on the edge: *make it lead the edge instead of sitting on it.* A
patch on the edge spreads back over road already laid as much as forward,
which reads as the end of the bridge being foggy rather than as the
bridge arriving. So the glitter hangs `PUFF_AHEAD` metres out in front,
along the straight between the edge now and where this span puts it.

There is no arc to run along: spec 0316 makes the owed reach a bigger arc
than the drawn one, and the two edges lie on no single curve. What joins
them is where the edge itself goes over the six seconds, and over one
span that path is very nearly straight.

**And the lead runs out as the span lands.** It is capped at what is left
of the stretch, so the glitter never hangs past the place the road is
going to, and the last thing it does is settle onto it.

**The band is deep enough to hold both ends of that lead.** A cloud is a
shell round the ball and the edge climbs as it goes, so leading by
`PUFF_AHEAD` up a slope this steep lifts the glitter about forty metres.
Hung off the lead alone the band carries clean off the road it is meant
to be leading, which is what it did. The floor goes under whichever of
the two ends is lower and the ceiling over whichever is higher.

**A patch and not the weather.** `reach` of nought is a cloud that reaches
everywhere, which is what every other cloud in this building is. A bridge
that lit the whole sky would read as a bug in about a second, so the reach
is held well under a span and the thing is wider than it is thick.

Nothing stands over a bridge that is not growing, which is `laying`'s own
answer and not a second account of when a span is on its way.

The volume is not in `sparkle_cloud`'s signature. A `VolumeId` belongs to
the engine and cannot be made up, so a function that took one would be a
function no test could call; the caller hangs the shape on afterwards and
everything else here is held.

## Acceptance criteria

- Nothing stands over a bridge that is not growing. —
  `bridge::tests::no_cloud_stands_over_a_bridge_that_is_not_growing`
- It goes in front of the working edge rather than over it. —
  `bridge::tests::the_cloud_leads_the_edge_it_is_lighting`
- And the edge it leads is still inside it. —
  `bridge::tests::the_cloud_still_holds_the_edge_it_leads`
- The lead runs out as the span lands, without ever backing away. —
  `bridge::tests::the_cloud_settles_onto_the_place_the_span_lands`
- It is a patch the size of the work and not the sky. —
  `bridge::tests::the_cloud_is_a_patch_and_not_the_sky`
- It carries its own light, so it glows at any hour. —
  `bridge::tests::the_cloud_is_its_own_light`
- Its colour turns through the road's own spectrum. —
  `bridge::tests::the_cloud_turns_through_the_colours_of_the_road`

### Verified by hand

- The six seconds read as the bridge growing rather than as a far edge
  moving. Answer a room, walk to the crane, work it, and watch from the
  deck. `--owed` stages a piece in the sling without walking the building,
  per spec 0413.

## Out of scope

The last span, which Jake says already reads and which this does not
treat differently: it gets the same glitter, and what makes it land is
what was already making it land.

The crane itself, which spec 0353 rebuilt member by member and which is
not what was unclear.
