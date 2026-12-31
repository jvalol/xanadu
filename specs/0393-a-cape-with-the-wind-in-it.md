# 0393 A cape with the wind in it

**Status:** implemented
**Date:** 2026-12-30

## Goal

The other half of what Jake asked for in the hall: *a cape flows, with
motion and wind.* Spec 0392 gave it the length and said plainly that the
motion was not done. Nothing on these figures has ever moved but their
legs.

Jake, picking between the two ways of doing it: *one mesh per wearer,
world wind.*

## Behavior

### One wind over the building

`WIND_FROM` is a yaw in the world, so all four of them lean the same
way whichever way they are facing. The cloth is built in the wearer's
own frame, so the direction has their facing taken off it before it goes
in. The alternative was one mesh for everybody, which is a third of the
cost and gives each of them a private wind: four of them stand within
sight of each other up here, and four winds is no wind.

So there is a cloak a wearer, which is what `CLOAKS` is: three for the
steading's rounds and one for the watchman at the top of the climb.
`people::cloak_of` says whose is whose, and
`every_wearer_has_a_cloak_of_their_own` reads the round count off
`valhalla::rounds` rather than trusting the constant, because a fourth
round added up there would hand two of them the same mesh and they would
lean together whatever they were facing, which is the whole thing this
spec is spending four meshes to avoid.

### The wind is in the cloth, not on the garment

Leaning the whole garment a few degrees about the throat was built
first. It is nearly free, needs no mesh at all, and it cannot be made to
work. The sideways travel is the drop from the throat times the sine, so
it is 50 millimetres at the forearm while the cloth clears the arm by
about 30, and widening the cape does not buy that back: the lean grows
with the drop and the flare does not, so a wider cape only moves the
place the arm comes through further down. Two widenings, two new binding
points.

So the swing is graded down the cloth instead: nothing at the shoulder
it is lying on, all of it at the hem, squared between, because cloth
hanging off a shoulder bends rather than hinging. And it swings rather
than slides: every ring keeps its own distance below the shoulder and so
rises as it goes over, which is what a hem on a pivot does. Sliding it
sideways would add a couple of centimetres at full gust and read as the
garment growing.

### And it only ever lifts

Even graded, a wind that moved the cloth both ways is held to 0.023 of a
radian — a degree and a third, which is invisible. That number is
measured rather than guessed: the hand hangs at 0.85 and the hem is at
0.73, so the arms run down nearly the whole cape, and on the stoutest
build the cloth clears the hand by nine millimetres. Solving for the
largest lean every build at every height would take gives 0.023.

So the side the wind is pressing flat is left exactly where it hangs and
only the side it is behind bellies out, by the square of how squarely it
is behind it. That is also what cloth on a body does: the upwind face is
against you and the downwind face is the one that flies. It lifts the
hem a quarter of a metre and never moves anything toward the arm at all.

## Acceptance criteria

- The wind takes the hem and lets the shoulder alone, and moves the hem
  far enough to see. —
  `people::tests::the_wind_takes_the_hem_and_lets_the_shoulder_alone`
- It never draws any of the cloth toward the body, from any quarter. —
  `people::tests::the_wind_never_presses_the_cloth_onto_the_body`
- It is one wind over the building, whichever way a wearer faces, and it
  blows the way `WIND_FROM` says. —
  `people::tests::the_hem_goes_one_way_whichever_way_the_wearer_faces`
- The cloth swings rather than slides, so it does not grow. —
  `people::tests::the_blown_cloth_does_not_stretch`
- Everybody who wears one has one of their own, counted off the rounds
  rather than off a constant. —
  `people::tests::every_wearer_has_a_cloak_of_their_own`
- And the figure anybody walks up to still matches its picture. —
  `tests::the_einherjar_is_drawn_close`, `tests::the_yard_fire_is_drawn`

### Verified by hand

- Four moments of the wind through the picture test's own camera.
- **It costs 0.85 ms a frame** at the hall's door: 8.25 against 7.38
  with the four rebuilds skipped, three rounds each, taken alternately
  and with nothing else of this building running. All of it lands in
  `rest`, which is where a mesh written over sits.

## Out of scope

**Walking into it.** A figure crossing the yard should have the cape
trailing behind them whatever the wind is doing, and `doing.walked` is
already to hand. It is a second term in the same place and worth having;
it is not this spec.

**Anything else in this building moving.** No grass, no smoke and no
banner answers to `WIND_FROM`, so nothing on screen can contradict the
direction and nothing agrees with it either. Four capes leaning one way
is the whole of the wind.
