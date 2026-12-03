# 0158 Storms that turn

**Status:** implemented
**Date:** 2026-12-03

## Goal

The weather in the storm track is gathered into lows that turn, so the
cloud there reads as systems with a shape rather than as scattered lumps
in the right latitudes.

## Why there is anything to fix

Jake: *do the swirls.* Spec 0157 put the cloud where a turning planet puts
it and said in its own out of scope that this was the other half: *what
says mid-latitude weather from orbit, as much as the banding does, is the
comma shape of a cyclone and the spiral in it.*

**Nothing in this sky turns.** Every field in it is value noise asked of a
direction, and value noise is isotropic: a lump is round, the lump beside
it is round, and no feature has an orientation at all. Banding changes how
much cloud a latitude gets and nothing about the shape of it. From a ring
that reads as a planet with the right climate and no weather on it.

## Behavior

**A handful of lows stand over the world**, in the latitudes where
cyclones form, which is the polar front. That latitude is read off spec
0157's `CELLS` rather than written again, because a cyclone forming on the
polar front is one fact and not two that happen to agree.

They do not sit in a ring. Each wanders off the track by its own amount,
or eight storms at one latitude is the fault this is fixing in a smaller
place.

**A low turns the field about itself.** The direction the sky is asked
about is rotated about the low's own axis before any field reads it: most
at the middle, nothing at its reach, and level at both ends because the
edge of a storm is where its wind runs out rather than a line the weather
crosses.

**The arms trail because the turn falls off.** The outside of a low turns
less than the middle, so a feature lying across it is drawn out into an
arc. That is the whole of where the spiral comes from: there is no second
field of arms and no shape anywhere that says comma.

**Half a turn, because past that it stops being cloud and becomes a
record.** What the warp does to a field is shear it: a point at distance
`d` and azimuth `a` is read at `a + turn(d)`, so the field varies as it
always did around the low and `turn'(d)` times faster across it. The first
build turned 1.15 turns at the middle, which displaces a feature about 80
degrees of arc halfway out, and what it drew was a set of thin concentric
rings about each low. Nothing about that reads as weather.

So the number to pick moves a feature about half its own width. Halfway
out the turn is half of the middle's and the arc a point travels is `d`
times it: at half a turn that is 11 degrees by 1.57, or 17 degrees of arc,
against the 60 and 30 degree features the first two of `ROLLS` carry and
which hold seven eighths of the field between them.

The sweep agrees with the arithmetic. At 0.20 nothing is visible, 0.35
draws sweeping arcs, 0.55 draws a hook you would call a storm, 0.70 shows
the first repeated rings and 0.85 is ringed throughout. Half is the round
number inside that, with the ringing three tenths away.

**They overlap, and nothing stops them.** The two closest middles of the
worked sky stand 29.9 degrees apart against a reach of 22, so a point
between them is turned twice about two different axes. What that comes to
is a composition rather than a rotation, and it is left as it is: an
overlap is two weather systems meeting, which is a thing that happens.
The tests that are about one rotation read only where one low reaches.

**It turns the way its hemisphere turns.** Counter-clockwise seen from
outside in the north and clockwise in the south, which is Coriolis.

**A warp and never an addition.** The low does not put cloud anywhere. It
turns the cloud that is already there, which spec 0157 put in that
latitude. So this takes no share of the cover and needs no mean taken off
it: a rotation moves the question and not the answer.

Measured, the warp itself adds nothing at all. One turning half's own
field, read over the whole ball, has a mean of 0.51254 warped against
0.51250 unwarped and the same range to four digits, which is what a shear
of a sphere about an axis means: each ring about the middle maps onto
itself, so the field's own distribution is untouched.

What does move is 1.57 points of lidded cover out of fourteen, and it
comes from everything in the sky that does *not* turn with the low: the
standing halves, spec 0157's bands and the overhead lift are all read at
the direction given, and what the sky leaves clear is a threshold on the
product of six shells. Turning one of them away from the others
decorrelates that product. Taking the bands out leaves 1.24 of the 1.57,
so they are a third of it and the halves are the rest. It is named here
rather than removed, because removing it means warping the ground and the
latitude, which is the next two paragraphs' whole point.

**One field for the whole column.** The lows come off the sky's own seed
and not a shell's, because a cyclone is a thing the whole sky does at
once: the sheet, the lumps and the wisps all wrap the same low, and three
columns of weather turning about three different middles is three skies.

**And they go round with the sky.** The warp is asked of a direction, so a
shell that turns carries its lows with it and the standing halves hold
theirs over the ground. Nothing here has a speed of its own.

**Only the halves that turn.** Spec 0143 splits each deck into what the
sea brews, which stands over the sea, and what the weather brings, which
crosses the world. A low is weather, so it warps the second and leaves the
first alone: a storm cannot wrap a coastline round itself, and spec 0142's
whole claim is that the cloud over water is over the water. Spec 0142's
own test reads the warped sky now and its margin is untouched, which is
the evidence for this being the right cut.

**And the bands read the direction given, not the one turned.** A band is
not weather. It is what the latitude is, and a storm cannot move a
latitude. Handed the turned direction, `banded` would read the band at
wherever the turn had taken the point, smearing every band edge inside a
storm by up to the storm's own reach.

**What it costs.** About 0.8 seconds of a ten second start, measured three
times interleaved against the same build without it: 10.05, 10.09 and
10.06 against 11.03, 10.72 and 10.82. The middles are worked out once a
thread and held, for the reason `holding` is one: a bake asks for them
twelve million times and a lock that sets once can only answer the first
seed, where the tests want several.

## Acceptance criteria

- The field turns inside a low's reach and is untouched outside
  it. — `sky::tests::a_low_turns_the_sky_about_itself`
- A low turns the way its hemisphere turns, both
  ways. — `sky::tests::a_low_turns_with_its_hemisphere`
- The cloud near a low lies along its turn rather than across
  it. — `sky::tests::a_low_draws_the_cloud_into_arcs`
- The lows put no cover into the sky and take
  none. — `sky::tests::the_lows_turn_the_cloud_and_do_not_add_any`

### Verified by hand

- Ride it and look: `./orbit --seed 123124 --radius 213451`. Whether a low
  reads as weather is Jake's to say and nothing here can ask it.

## Out of scope

**A front as a front.** The sharp leading edge of a cold front, and the
temperature either side of it that makes it sharp, is a thing this sky has
no quantity for. The turn gives the spiral; it does not give the edge.

**Storms being born and dying.** These stand for a run and go round with
the sky. A low that deepens over a day wants spec 0140's lag machinery
pointed at a place rather than at a deck, and that is its own piece.

**The tropics.** Hurricanes form at ten to twenty degrees and turn harder
than anything here. The polar front is where the bulk of the visible
spiral weather is and is all this puts storms on.

**`shell_bumps` and `shell_clouds` reading two weathers.** Found while
reading for this and left alone: `shell_bumps` normalised the system field
with `weather_spans(sky)` while `shell_deep` samples it at the half seed,
where `shell_clouds` uses the half seed for both. The relief was therefore
stretched against a field it does not sample. Both are spans of the same
kind of noise so they sit close, which is why nothing had shown it. Fixed
since, under spec 0153, and reading for it turned up the larger fault
underneath: the sample itself was at the half seed where spec 0140 says the
field is the sky's, so every shell had its own weather.
