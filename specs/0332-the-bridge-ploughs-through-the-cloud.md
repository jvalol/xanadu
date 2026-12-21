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

## Acceptance criteria

- billows stand where the bridge is inside a deck, and nowhere else —
  `bridge::tests::billows_stand_where_the_deck_is`
- none of them crosses the road, at any length —
  `bridge::tests::no_billow_stands_over_the_road`
- and the landing has them all the way round when it is in one —
  `bridge::tests::a_landing_in_a_deck_is_ringed`

### Verified by hand

- `./stand --spans 3` at the head, which stands in the cirrus deck.
