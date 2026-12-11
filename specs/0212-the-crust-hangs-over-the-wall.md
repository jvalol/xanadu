# 0212 — The crust hangs over the wall

**Status:** implemented
**Date:** 2026-12-09

## Goal

Put the crust's edge on the tub's wall, rather than wherever the grid
happens to put it.

## Why there is anything to fix

Jake, 2026-12-09: *fix the shoreline bug.*

The crust is cut where its own thickness crosses `FOAM_EDGE`. That
crossing is found by reading the thickness at two corners of a grid and
walking the straight line between them. A corner outside the tub
returned nothing at all, so a walk from a corner inside at full depth to
a corner outside at zero crossed the threshold wherever that arithmetic
put it, and nothing in it knew where the wall was.

The grid is 140 cells over 18 metres, so a cell is 12.9 cm and the walk
could put the crust's edge most of a cell past the shell. Measured over
160 steps of the churn, the furthest corner stood **15.3 cm** outside a
wall whose rim is 12 cm high.

Four specs claimed foam stays in the tub and all four checked the
spheres, which are a middle and a radius and are easy to check. Nobody
asked the crust.

## Behavior

`spa::foam_at` returns a signed depth: positive inside, and past the
wall, how far past rather than nothing. A walk between two corners then
crosses zero on the wall and `FOAM_EDGE` just inside it.

The ramp is linear and not a smoothstep, because a straight line between
two corners reproduces a straight ramp exactly and a curve only
approximately.

`FOAM_SHORE`, 0.55 m, is how far either side of the wall the depth is
read as that slope. It is wider than the cell that reads it, and it was
swept rather than derived: the two corners being walked between carry
different noise as well as different depths, so the crossing is only as
true as the ramp is wide against that difference. Furthest past the wall
over the whole churn: 15.3 cm with no ramp, 2.1 cm at 0.22, 4 mm at
0.35, nothing from 0.50.

`spa::foam_skin` floors a corner's height at the water it floats on, so a
signed depth never puts a corner under the surface.

The ramp thins the crust's last half metre, and the edge is cut at an
absolute 4 mm, so coverage fell from 43 per cent of the tub to 40, which
is the floor spec 0205 set and is rafts on open water. Spec 0211 had
already taken it from 65 to 43 the same way and neither change was about
coverage, so `FOAM_FROM` goes 0.44 to 0.36 and puts it back at 65 and 58
over the churn.

## Acceptance criteria

- no corner of the crust stands outside the tub, at any moment of the churn — `spa::tests::no_foam_hangs_over_the_tub`
- and the reading can still tell outside from inside, since the grid's own outer corners are outside a turned wall — `spa::tests::no_foam_hangs_over_the_tub`
- and the crust still covers much of the tub, which thinning its edge had cost it — `spa::tests::the_crust_covers_much_of_the_tub_and_not_all_of_it`

## Out of scope

- The staircase on the crust's edge at close range, which is the grid
  showing through the contour and is a different fault at the same place.
- The water and the shell taking no light while the crust glows.
