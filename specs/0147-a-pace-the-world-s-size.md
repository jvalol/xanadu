# 0147 A pace the world's size

**Status:** implemented
**Date:** 2026-12-02

## Goal

How fast you go scales with how big the world is, except where there is
something to stop at.

## Why there is anything to fix

`SPEED` is 4.2 metres a second and `RUNS` doubles it, both picked against a
building a hundred and fifty nine metres across on a world two kilometres
round. Spec 0145 made the radius a parameter. At `--radius 213451` the world
is 1340 kilometres round, and crossing it at the arcade's own flight takes
nine and a half hours.

Jake: *the running speed should scale with the radius. but not everywhere,
within reason. when flying. indoors, near noticeable things like the pond and
the village and heimdall/valhalla.*

## Behavior

**The stretch is how much further you can see than you could standing in the
arcade.** `sees_out_to(radius, up)` over `sees_out_to(AROUND / tau, EYE)`,
held at one from below and `STRETCHES_MOST` from above.

**The horizon and not the radius.** The first build took the radius alone,
which says how big the world is and nothing about how much of it is in front
of you: it stretched a walk on the ground and a flight six kilometres up by
the same twelve, and from six kilometres up over a world 213 kilometres in radius
you can see fifty-two of them. Jake, from that height: *at that elevation i'm
not moving fast enough.*

How far away the thing you are going to is, is how far you can see, and one
ratio answers the radius and the height together. On the ground of that world
you see 851 metres against the arcade's 33; from six kilometres up, 52,082.

**Four hundred, and the stretch has to earn it.** A hundred and fifty was
the first answer to that, and spec 0166 gave the ground something to fly to.
Jake, with a clip of it: *the velocity is too slow.*

**In the air this number is the speed, and the horizon is not.** The cap
binds where you can see it times as far as you can standing in the arcade,
which on a world 213 kilometres in radius is 52 metres up at a hundred and
fifty and 369 at four hundred. Everything above that is one pace, so
`stretches_to` is a ramp for the ground and the first few hundred metres and
the cap is flight. Written down because the name says otherwise.

So it is set by what flight should feel like, and what it should feel like
is crossing what you can see in a few seconds. Running, through `RUNS` and
`FLIES`, four hundred is 13,440 metres a second: the 46 kilometres you see
from five kilometres up in three and a half, a world's lap in a hundred, and
the garden to spec 0166's nearest range at 37 kilometres in under three. A
hundred and fifty was nine seconds to that horizon and four and a half
minutes round.

What makes a cap this high safe is that the only way to reach it is to be
hundreds of metres up, which is where the building is not; that the stretch
falls back to one near anything worth stopping at; and that a dive is
stopped by what it meets rather than passing through it, the move being a
swept sphere rather than a stepped point.

**One indoors**, which is a roof over you and not a wall in sight.
`sees_outdoors` is true in any room with a window, so the question asked is
`the_sky_reaches_me`.

**And the air over it all is not it.** The distance to a noticeable thing is
horizontal, because the bridge goes up and Valhalla stands at the top of it;
taken alone that means a flight straight up over the garden never gets any
further from the garden. Jake, with a clip: *i seem to have gotten stuck.*
Replaying it: 33.6 metres a second at thirteen kilometres up and 125 metres
from the garden, against 13,440 four kilometres away at the same height, and
ten seconds of walking pace to climb out of it sideways.

So the horizontal distance is taken against the height over the top of
everything in the list rather than over the ground. Bifröst's `RISE` is 26
metres and the hall at the end of it sits under that, so everything this
building has is inside the first 26 metres and nothing that walks or climbs
any of it reads a height at all. What it adds is the air above the lot, where
a climb is as much a way out as a walk is.

**And one near anything worth stopping at.** `noticeable` is the garden, the
pond, the village, the steading, both ends of heimdall's bridge, and spec
0133's shore. Each from that module's own account of where it stands, because
a second list of where the village is, is a list that comes apart from the
village.

**A hundred and forty metres of your own pace**, which is most of the way to
the field's own reach: by the time the village is a thing rather than a smudge
you are walking at the pace it was built for. Then two hundred more for the
stretch to arrive, smoothed, because a line you cross and double your speed at
is a line you can feel.

**Horizontal distance, because the bridge goes up.** Valhalla stands at the
top of it and the shore at the bottom, so a straight distance would have you
crossing the sky at a run while standing over the steading.

**One at the arcade's own eye height on the arcade's own world**, so every
step anybody has walked in this building is the step it was. Flight over that
world is not unchanged, and should not be: eight kilometres up over a world
two kilometres round you can see 487 metres against 33, and crawling there was
the same fault at a smaller size.

**`stretches_to` is its own function** so the arithmetic above it can be asked
questions. `world::radius` is read once and kept, so a test process has one
world for its whole life and could otherwise only ever check this at one size.

## Acceptance criteria

- The default world stretches nothing, indoors stretches nothing, every
  noticeable thing stretches nothing, the open stretches fully, and it arrives
  as a ramp. — `tests::the_world_s_size_stretches_the_pace_and_not_everywhere`
- A dive at the pace the cap allows, 112 metres a frame, still stops at the
  ground. — `tests::a_dive_at_the_capped_pace_still_stops_at_the_ground`
- Thirteen kilometres over the garden stretches fully, a hundred metres over
  it already does, and the top of the bridge does not. —
  `tests::the_air_over_the_building_is_not_the_building`

### Verified by hand

- **`--radius 213451`**, where crossing the ground is the thing the stretch is
  for.

## Out of scope

**A stretch that knows what you are doing.** Walking, running and flying all
take the same multiplier, since flight already multiplies by `FLIES` on top of
it. Running on the ground of a world 213 kilometres in radius is 26 times the
arcade's own run, which is what asking for that world asks for.

**Anything indoors on a large world.** The arcade is the size it was whatever
the world is, so a big world's building is a smaller share of it. That is spec
0145's own out-of-scope and this does not change it.

**Collision at speed.** The cap is what keeps the step under what the walk can
answer for. Past it the honest fix is a swept test rather than a bigger number.
