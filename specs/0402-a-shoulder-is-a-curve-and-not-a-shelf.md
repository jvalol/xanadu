# 0402 A shoulder is a curve and not a shelf

**Status:** implemented
**Date:** 2026-12-31

## Goal

Cloth going over a shoulder turns the way cloth turns, in enough rows
to show it.

## Behavior

The cloak's profile had two faults and they hid each other.

**One ring over the whole shoulder.** `CLOAK_SHOULDER` is 49 millimetres
of a cloak 740 long, and `v` ran straight down the length, so at
`CLOAK_STEPS` of 14 the shoulder got **0.93 of a row**. Every bit of
curve that makes a shoulder a shoulder was drawn as a single flat band,
and no profile however smooth could have come out as anything else.
`cloak_down` bends `v` so `CLOAK_OVER_ROWS`, five of the fourteen, land
on the shoulder and the nine below carry a fall that is very nearly
straight. Rows where the bend is, rather than more rows: `v` costs the
same either way. A whole number of them, because at 0.34 of `v` the
fifth row straddled the shoulder's edge and turned 2.1 where the four
above it each turned 1.9.

**Three straight segments and a crease.** `CLOAK_SHAPE` was a polyline
of four points read by a linear `through`, so the shoulder was three
cone frusta: slopes of 3.64, 5.45 and 4.18 out per metre down, landing
on a fall of 0.036. The last of those is a near-flat shelf meeting a
vertical tube, and that corner is what reads as stacked geometry. One
curve now, which lands on the shoulder's edge going straight down so
the fall below carries on from it with no corner at all.

Three curves were built before one was kept, and the two that lost are
worth the lines because both are defensible and both look wrong:

- A **quarter ellipse** leaves the throat horizontal, which is what the
  top of a real shoulder beside a neck does. It puts 61 per cent of the
  flare in the first of the five rows, and in five bands a true thing
  drawn coarsely is a flat collar.
- A **quarter sine** spends 32 per cent there, which is even, but it
  flattens too fast at the end: the last band turns 2.5 where its
  neighbours turn 1.4.
- A **parabola** has its slope fall off straight, so every band turns by
  the same 1.8, which is as even as five bands get.

`cloak_down` is now the one account of how far down from the throat a
`v` has fallen. `cloak_profile`, `cloak_open` and `cloak_caught` each
had their own `(1.0 - v) * CLOAK_TALL`, which agreed while that was a
straight line and would not have survived this one being bent.

## Acceptance criteria

- The shoulder gets at least four of the cloak's rows. —
  `people::tests::the_cloth_turns_a_shoulder_rather_than_creasing_over_it`
- No band of the drawn profile turns by more than 2.0 out per metre
  down, against the 4.15 of the crease it replaces. — the same test
- An arm still clears the cloth, measured against `cloak_open`'s new
  heights. — `people::tests::no_arm_or_hand_goes_through_the_cloth`

### Verified by hand

- The shoulder rolls rather than creasing. Run
  `./stand --pose "-2207.17 2161.37 28.00 2162.71 183.1 -16.8 917.4"`
  and look at the seated figure's near shoulder.

## Out of scope

The section's shape round the body, which is still a superellipse
squared at the shoulders and round at the hem. This spec is about the
profile down the cloak and changes nothing across it.
