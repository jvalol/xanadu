# 0157 Weather in bands

**Status:** implemented
**Date:** 2026-12-03

## Goal

The cloud over the globe is laid out the way a turning planet lays it
out: a bright band on the equator, two clear belts either side of it, and
the cloudiest latitudes well away from both.

## Why there is anything to fix

Jake, from a clip of the ride: *the clouds look great themselves, the
distribution is too equal across the planet, like the globe's weather
system is uniform. that's not how weather systems work.*

**The sky has no idea what latitude is.** Every field it reads is value
noise in three dimensions, asked of a direction, and that is isotropic by
construction: spec 0138 chose it for exactly that, so the clouds would
stop draining at the south pole. What it buys at the pole it pays
everywhere else. A blob of weather is as likely on the equator as at
forty degrees, and no belt of the world is drier than any other.

Measured, as lidded cover per ten degrees of latitude, over five sky
seeds and a hundred thousand directions at the weather's own fair cover
of 0.60:

| band | lidded | band | lidded |
| --- | --- | --- | --- |
| 0-10 | 14.0% | 50-60 | 12.8% |
| 10-20 | 13.9% | 60-70 | 10.7% |
| 20-30 | 16.2% | 70-80 | 8.7% |
| 30-40 | 12.9% | 80-90 | 14.9% |
| 40-50 | 14.5% | | |

**That is a flat world with noise on it.** The spread is three parts in
twenty and it points the wrong way: the cloudiest band is 20 to 30
degrees, which on Earth is the clearest belt on the planet and the one
every major desert sits in. The bump at the pole is `OVERHEAD_LIFT`,
which is the sky over the arcade and not a climate.

**There is a regional term already and it is not this one.** Spec 0140's
`SYSTEMS` makes the cover a share of what it is here rather than one
number for the whole globe, which is what answered *the globe is almost
entirely covered with that layer*. It varies the weather from place to
place. What it cannot do is say that one place is drier than another for
good, because its field has no preferred direction.

## Behavior

**Air rises in some latitudes and sinks in others, and cloud is where it
rises.** Three cells to a hemisphere, named at their turning points:

| latitude | what it is | cloud |
| --- | --- | --- |
| 0 | the doldrums, air rising off the warmest water | most |
| 28 | the horse latitudes, air sinking | least |
| 57 | the polar front, air rising | most |
| 90 | the polar high, air sinking over ice | less |

Between them the curve is smooth with a level top and bottom at each
named latitude, because a cell's edge is where the air turns over rather
than a place the weather crosses.

The pole is not as clear as the horse latitudes. Cold air over ice
carries a low sheet, so it is drier than the storm track and nothing like
a desert.

**It is a redistribution and never an addition.** The band term is taken
against its own mean over the ball, area weighted, so what it does is
move cover from one latitude to another and the sky's own cover is
untouched. Every number above this in the sky obeys that: spec 0143's
shares are exponents so a deck split in two leaves what the one deck
left, and spec 0140's cover is divided between decks rather than taken by
each. A term that lifted the equator without clearing the subtropics
would be the weather asking for six tenths and getting seven.

**The mean is computed and not written down.** The table is four numbers
that may well move once Jake has looked at it, and a mean beside them is
the second list that drifts. It is worked out from the table itself, once,
and cached.

At the table as it stands this changes little: the curve's own area
weighted mean is 0.072, so uncentred it would lift the whole sky by 0.014
out of a cover that runs to one. It is here for the next table rather than
for this one. A wetter equator or a drier pole is a hand on one end of a
curve whose mean nobody is watching, and the centring is what makes that
hand safe.

**It goes in where the weather goes in.** `where_the_weather_is` is the
one place the sky says how much of its cover lands in a given direction,
and the bands are the standing half of that same question: the blobs are
the weather passing and the cells are the weather that is always there.
One place, so there is no list of five call sites to keep in step.

**How hard it bands is one number**, `BANDS`, against spec 0140's
`SYSTEMS` for how hard the weather blobs. The circulation is the climate
and the blobs are the weather, so the climate is the stronger of the two
by a little and the weather still crosses it: a storm track with no
storms in it is a stripe, not a latitude.

## Acceptance criteria

- The doldrums and the polar front carry more cloud than the horse
  latitudes, by half again or
  better. — `sky::tests::the_circulation_bands_the_cloud`
- The band term moves no cover into or out of the sky, within a tenth of
  a per cent. — `sky::tests::the_bands_only_move_cover_about`
- The pole is drier than the storm track and wetter than the horse
  latitudes. — `sky::tests::the_pole_is_not_a_desert`

### Verified by hand

- Ride it and look: `./orbit --seed 123124 --radius 213451`. The bands
  are the thing to judge, and only Jake can say whether the world reads
  as a planet.

## Out of scope

**Storms that turn.** What says mid-latitude weather from orbit, as much
as the banding does, is the comma shape of a cyclone and the spiral in
it. That wants the noise field warped about a moving centre and is a
piece of work of its own. This spec lays the bands down; it draws no
swirl in them.

**A season.** The real bands move with the sun through the year and the
ITCZ sits north of the equator on the average. The sky has a day and a
month, per spec 0138, and no year to hang this on.

**The ground's own tie.** Spec 0142 already makes cloud come off water
and 0144 reads it at three scales. The bands multiply nothing there: a
desert in the doldrums is still a desert, which is what the two terms
being independent means.
