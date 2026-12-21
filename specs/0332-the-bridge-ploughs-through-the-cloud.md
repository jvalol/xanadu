# 0332 The bridge ploughs through the cloud

**Status:** implemented
**Date:** 2026-12-20

## Goal

Show the weather Bifröst is cutting through, now that it cuts through
it.

## What Jake asked for

2026-12-20, straight after spec 0331 took the cloud off the road: *the
bridge and platforms should have billowing types of cloud and
atmosphere surrounding them on the sides, possibly above and below, as
though they are plowing through.*

## Why it is the other half of 0331

Spec 0331 is a hole in the weather and nothing else. It says what you
cannot see and leaves the frame at the head a slab in clear air, which
is honest and says nothing about how high you are. The climb crosses
three cloud decks and two of the six landings stand inside one. What
was missing is the cloud banked against the thing that is clearing it.

## Behavior

Where the bridge stands inside a cloud deck, that deck's own weather
piles against it.

**The deck's own, and not a new kind of cloud.** A billow is drawn with
the same billboard, the same eight faces, the same alpha and the same
sun shading as `sky::puffs`, and takes the deck's own colour for the
hour. What differs is the scale: a lump on the deck is about 190 metres
across, which is right at a kilometre off and is a wall at the rail, so
a billow is `BILLOW_WIDE` and a few metres.

**Down the flanks, and under.** `BILLOW_OUT` past the kerb either side
of the road and round all four sides of the landing, each one sunk by
`BILLOW_UNDER` of its own width so the pile is mostly below the road
and spills up past the parapet. Nothing is drawn over the road, which
needs no rule: spec 0324 draws the road at `OVER_ALL`, above anything
the sky hangs.

**And the road's mouth stays open.** The ring's east run crosses the
way you arrive, so a billow there stands in the doorway you walk
through. It leaves `WIDE * 0.5 + BILLOW_OUT` either side of the road's
middle clear, which is the same open side spec 0327 leaves in the
parapet. Found by the test below and not by eye.

**Only the stretch inside the deck.** `bridge::billows` is given a
deck's height and its depth and answers for the part of the climb
inside that band, so the cloud is somewhere and the clear air between
decks is somewhere else. Climbing out of one is the picture.

**Still, and not drifting.** A billow is fixed to the structure. The
bridge does not move, so what reads as ploughing is the cloud banked on
it rather than anything in motion, and a drift would want its own clock
to stay out of the picture tests.

**The faces and the quad come out from behind `PUFFS`.** The eight
cloud pictures and the plane they are drawn on were made only when that
flag was set, which holds back spec 0165's four thousand bodies of sky.
The cost is the bodies; eight pictures 128 across and one plane are
not, and a second set of cloud faces for the bridge would be two lists
of one thing. The quad is an ordinary mesh where the deck's lumps are
shells, because these stand among the bridge's own stone and have to be
hidden by its parapet.

## What came back

Half an hour later, off his own clip: *it reads more like floating
cotton balls. they should at least blend well with the existing clouds
and atmosphere.*

He is right, and the reason is that the first build borrowed the wrong
half of spec 0165. A lump on a cloud deck is drawn at `PUFF_ALPHA`,
0.96, and shaded from `PUFF_SHADE` to `PUFF_SUNLIT`, 0.34 to 1.62.
That is the round modelling that makes a cumulus tower a kilometre off
read as a solid thing with a lit side, and it is right there. At the
rail it is a cut-out: an opaque white ball with a shadow on it, beside
a sky whose clouds here are a painted sheet, soft and low in contrast.

Four changes, and none of them is the geometry:

- `BILLOW_ALPHA` is 0.30, so three or four overlapping make the thick
  of a bank and nothing is solid at its edge.
- `sky::BILLOW_LEANS` is 0.05, so the sun is on one flank and nothing
  more. The colour is the deck's own and stays it.
- `BILLOW_WIDE` goes from 7 to 17, which is wide enough to dwarf a
  road six across. A lump you can count is a ball.
- and `BILLOW_TALL` lies them down at about half their width, which is
  what a bank does.

## And then it span

Off a longer clip, the same evening: *the new clouds rotate at an
accelerated rate for a bit.*

Spec 0165 rolls a lump on a deck so its own right points at the sun,
because the sun's side of the mottling is baked into the picture and
the roll is what keeps that side lit. A whole day here is `sky::DAY`,
twenty seconds. So the roll turns three times a minute, and fastest of
all as the sun passes near the line from the eye to the lump, where the
projection it is taken from is shortest: that is the *for a bit*. Out
on a deck it is a featureless thing a kilometre off and nobody sees it
turn. At the rail it is the only thing moving.

`bridge::billow_turn` faces the eye and holds the billow upright
instead. Nothing is lost: the roll bought the sun's side of the
mottling, and `sky::BILLOW_LEANS` had already flattened that to a
twentieth of the colour.

Writing it as a function to hold with a test paid for itself on the
first run. `up × facing` rather than `facing × up` is a left-handed
basis and hangs the quad from its own top, which on a cloud shows as
nothing at all.

## Cloud across the bridge stays

Flagged for him when the lumps went from seven across to seventeen: at
the far end they are wide enough to drift across the road's line in
view, soft, more haze than cloud, and cloud over the road is where this
whole run of reports started. His answer, 2026-12-20: *clouds on the
road work, the way they are if by road you mean bridge.*

They do mean the same thing. The road is the deck's own surface, the
rainbow you walk on, which is the word this file uses throughout and
which `RIDE_TAKES` traces back to Bifröst being the road the gods ride
to the well. So this is not a carve-out and nothing is added to keep
the billows off: it is the earlier complaint answered, since what was
wrong there was the deck fogged flat and grey by `in_the_cloud`, and
weather you can see ploughing past is the opposite of that.

## A bank, not a fence

Two frames from him, one standing in the cloud below the deck and one
at the head looking down the road: *it looks better when you're in it
than outside it.*

From inside, what you are in is the deck's own body, a smooth mass. The
billows were a line one lump deep at a fixed distance from the kerb,
and looking along the road is looking down that line: seven lumps you
can count, each with its own edge, in clear air. Seventeen across at a
hundred metres is small on screen, and small and separate is the
cotton ball again at a different size.

Three things, all of them making a single lump harder to pick out:

- `BILLOW_WIDE` goes from 17 to 42, with the pace out to 9, so there
  are fewer and each is big enough that several overlap wherever you
  look.
- `BILLOW_ALPHA` drops to 0.16 to pay for the overlap, and
  `BILLOW_THINNEST` gives each one between 0.40 and 1.00 of that, so
  no two edges are the same weight.
- `BILLOW_SPREAD` lets one wander up to 14 metres out from its line,
  outward only, which gives the bank a depth it did not have.

Outward only is the part worth writing down. Inward is the road, the
clearance is the one thing here that has to hold, and a jitter that
can spend it is a jitter that will.

## Acceptance criteria

- billows stand where the bridge is inside a deck, and nowhere else —
  `bridge::tests::billows_stand_where_the_deck_is`
- none of them crosses the road, at any length —
  `bridge::tests::no_billow_stands_over_the_road`
- and the landing has them all the way round when it is in one —
  `bridge::tests::a_landing_in_a_deck_is_ringed`
- and one stands up whatever the hour and wherever it is seen from —
  `bridge::tests::a_billow_is_held_upright`

### Verified by hand

- `./stand --spans 3` at the head, which stands in the cirrus deck.
