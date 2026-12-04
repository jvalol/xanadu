# 0163 The far sea wears its average

**Status:** implemented
**Date:** 2026-12-04

## Goal

Past `land::MAPS_FROM` the sea is drawn in `land::far_tone`'s one colour
rather than in its grain picture, so it carries the same colour at that
distance without carrying a four metre pattern laid once across a planet.

## Why there is anything to fix

Spec 0150 made `land::far_tone` the only answer to what the ground looks like
out there: a kind's `tone` times its grain's own average, written into the
map, so a world does not change colour at the height where the grain stops
being worth drawing. The land went over to it. The sea did not.

The sea out there is the far ball itself, and the far ball's `uv` is the
map's: nought to one over the whole world. So the draw was handing it the sea
grain, a picture cut for about four metres of water, stretched once across
1,341 kilometres. At the waist that is a smear nobody reads as water. At a
pole every column of the picture is squeezed into a point, and the pole is
directly under the building, so what it drew was a fan of pale streaks
meeting under the arcade and running out across the ocean.

Jake, from 30 km up: *there's a whitish dot in the lower middle left from
which radial lines seem to extend in the water*. The streaks are this. The
dot beside them is something else and is not this: it survives the fix,
and spec 0164 is what it was.

## Behavior

**The far sea is `TextureId::WHITE` tinted by `land::far_tone(Kind::Ocean)`.**
The same construction the land already uses out there, and the same number:
the grain's average is in `far_tone`, so the colour does not move at the
handover.

**Near ground is untouched.** Under `MAPS_FROM` the sea is still `tone` times
the sea grain on `world::ground_mesh`, which gives each ring its own tile
count and so lays the grain at the size it was cut for all the way to a pole.

## Acceptance criteria

- The sea's colour does not move at the handover. Measured straight down from
  9 km over the pole, a 300 by 300 patch of open water read a mean of 218.19
  of 765 before and 218.00 after, which is a fifth of one code value. —
  verified by hand, no test: nothing in xanadu asserts over a scene's pushes.
- The streaks are gone. The same patch read a standard deviation of 3.10 and
  a range of 209 to 228 before, and 0.00 and 218 to 218 after. — verified by
  hand.

### Verified by hand

- `./stand 0 9000 0 9001.54 0 -88 653.1 --seed 123124 --radius 213451`, shot
  before and after.

## Out of scope

**The pale disc at the pole.** A disc about 660 metres across, centred on
the origin, which is Jake's *whitish dot*. It is not this draw: it is older
than this, and shot after this fix it is still there. Spec 0164 has it.

**The near ground's seam.** `world::ground_mesh` rounds each ring's tile count
so the grain meets itself where `u` comes back to nought, and the rounding
leaves a line running pole to pole which is visible from a thousand metres
straight down. Named here because it was seen in the same frames. Not touched.

**Anything the sea does near to.** This is the draw past `MAPS_FROM` only.
Spec 0075's water and whatever the chop is painted with are under it and
unchanged.
