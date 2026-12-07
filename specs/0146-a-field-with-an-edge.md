# 0146 A field with an edge

**Status:** implemented
**Date:** 2026-12-02

## Goal

The field fills a bounded amount of ground, whatever the world's horizon is.

## Why there is anything to fix

Spec 0138 bounded `field::reaches` by your own horizon, which took the orbit's
stutter out: a reach that grew with your height was sixteen kilometres and
sixteen million cells from a ring, and the horizon bounded it to 447 metres.

That works because a two kilometre world's horizon is 221 metres from ninety
up. Spec 0145 made the radius a parameter. At a radius of 213 kilometres the
same horizon is 6.2 kilometres, and `cells_round` walks a square of cells out
to it every frame, which is 2.4 million of them.

Jake, at that radius: *at large numbers it gets extremely stuttery.* Measured
at that pose: 86.90 ms of work a frame against a 120 Hz budget of 8.33, with
the 95th at 98.44 and the worst frame at 730.75, and the GPU at 14.04.

## Behavior

**`field::FILLS_NO_FURTHER` is the most ground the field ever fills.** Five
hundred metres, which is a quarter of the lap this was written on.

The two paragraphs that stood here said that was a quarter of the lap *the
game was built on*, so the cap sat exactly where the default world's horizon
tops out and nothing changed at any height on it. That was true when it was
written and the lap has moved: `WRITTEN_ON` is two kilometres and `AROUND` is
twenty, so this world's horizon tops out at five thousand and the cap is a
tenth of it. Corrected on 2026-12-06 by spec 0184, which also says what the
cap actually costs.

**Its own number and not `LUMPED`.** They agree at five hundred and they are
two questions: where a tree stops being worth its limbs, and how much ground
is worth sowing at all. Either could move without the other.

**The horizon still bounds it where the horizon is shorter**, which is every
world at or under the default size and every height on a larger one until the
horizon passes five hundred metres.

Measured after, at the same pose and radius: 7.63 ms of work against 86.90,
the 95th at 8.08 against 98.44, the worst frame at 8.29 against 730.75, and
the GPU at 5.63 against 14.04.

## Acceptance criteria

- The field fills a bounded amount of ground at every radius and every
  height. — `field::tests::the_field_fills_no_more_ground_than_it_is_allowed`
- And the cap is under this world's own horizon limit, so it bites rather
  than costing nothing. — `field::tests::the_field_fills_no_more_ground_than_it_is_allowed`

### Verified by hand

- **`--radius 213451` at ninety metres**, which is where the stutter was, and
  where the view is unchanged because five hundred metres of field still
  fills a frame looked down into.

## Out of scope

**A tree line.** Looked at level rather than down, a big world now has bare
ground past five hundred metres where it had trees. `field::horizon`'s hills
are what stands in the far distance and they are stood round the eye, so
nothing about them changes; what is missing is the band between.

**The home cap on a large world.** `land::homed` makes the garden's own ground
the field's reach in radians, which at this radius is seven ten-thousandths of
one. Spec 0145 clamped the cap from above and not from below, so a large
enough world puts the arcade on whatever the noise gives it.
