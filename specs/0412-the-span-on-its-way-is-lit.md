# 0412 The span on its way is lit

**Status:** implemented
**Date:** 2026-12-31

## Goal

Jake, off a clip of the whole climb: *the gantry laying the next piece
could be more clear in the transition between pieces. The final one
delivering the user to Valhalla is great, the ones between need a little
more clarity as to what is happening.*

His own answer, in the same message: *the rainbow bridge growing with a
sparkly kind of glow from where it ends now to where it will end after
the piece is placed.*

## Behavior

The last span reads because arriving somewhere is its own event. The five
before it are six seconds of deck winding out of a cut end, and from the
landing the only thing that moves is the far edge of a road you are
standing on, which is the one direction you cannot see it move from.

So while a span is winding out, the air between where the deck ends now
and where it will end is lit. `bridge::kindling` puts `SPARKS` of them
along that stretch.

**On the path the head itself takes, which is the only curve that joins
the two ends.** Spec 0316 made the deck a whole arc at whatever size it
has reached rather than the finished curve stopped early, so the span on
its way is not further along this curve: it is a bigger curve that has
not been drawn yet, and the two heads do not lie on one arc at all. The
first build of this read the coming head as a point part way along the
owed arc and hung a line of sparks four hundred and fifty metres above
the road. What does join the ends is where the head goes over the six
seconds, which is `deck_at(reaches, 1.0, far)` read at every reach
between the one the deck has and the one it is owed.

Over a single span that path comes out very nearly straight, so this is
not about a visible bend. It is about the ends: read any other way the
two of them are hundreds of metres from the road. A first pass at a test
for the bend went green against a straight-line control, because a
straight run in the flat frame comes back curved round the ball, and it
was dropped rather than weakened.

They are placed on the ball, as the deck's own corners are. `deck_at`
answers in the flat frame, and a spark left flat stands tens of metres
off the road it is lighting.

A spark rises `SPARK_RISES` off that path over `SPARK_LIVES` seconds and
goes out, swelling in and shrinking away on a sine so nothing pops, and
each starts at its own point in that life, so the shower is steady rather
than a pulse.

**A spark's colour is where it stands across the road.** `spectrum` is the
deck's own seven stops, so a spark on the south edge is the red end and
one on the north is the violet: the shower is the rainbow arriving rather
than white sparks over a rainbow, and the span that lands is the thing
the light was already drawing.

**The stretch shrinks and the count does not.** As the deck comes up the
same number of sparks covers less of it, so the light gathers ahead of
the working head and condenses into the road as it arrives. The
alternative, a fixed density, thins out to nothing at exactly the moment
the thing is supposed to be landing.

**And one at the far end is bigger than one underfoot.** The stretch runs
a couple of hundred metres out and several hundred up, so sparks of one
size are thumbnails at your feet and nothing at all where the span is
going, which is the half of it Jake asked to be able to see. `SPARK_SWELLS`
is a concession to the eye, but not only that: the arc the deck is growing
into is a bigger arc than the one it has, so the road under the far sparks
really is the wider one.

Nothing is lit when nothing is winding out, which is `laying`'s own
answer and not a second account of when a span is on its way.

## Acceptance criteria

- Nothing is lit over a bridge that is not growing. —
  `bridge::tests::nothing_is_lit_over_a_bridge_that_is_not_growing`
- The light runs from the head of the work to where the span will end,
  and neither short of it nor past it. —
  `bridge::tests::the_light_runs_from_the_head_to_where_the_span_will_end`
- It is carried onto the ball, where the road is. —
  `bridge::tests::the_light_stands_on_the_road_and_not_beside_it`
- It closes up as the deck arrives. —
  `bridge::tests::the_light_closes_up_behind_the_deck`
- A spark rises off the deck and goes out rather than standing still. —
  `bridge::tests::a_spark_rises_and_goes_out`
- Its colour is the deck's own spectrum read across the road. —
  `bridge::tests::a_spark_wears_the_colour_of_the_road_under_it`

### Verified by hand

- The six seconds read as the bridge growing rather than as a far edge
  moving. Answer a room, walk to the crane, work it, and watch from the
  landing.

## Out of scope

The last span, which Jake says already reads and which this does not
treat differently: it gets the same light, and what makes it land is
what was already making it land.

The crane itself, which spec 0353 rebuilt member by member and which is
not what was unclear.
