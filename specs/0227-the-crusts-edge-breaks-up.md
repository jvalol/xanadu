# 0227 — The crust's edge breaks up

**Status:** done
**Date:** 2026-12-09

## Goal

Stop the foam ending on a line.

## Why there is anything to fix

Jake, 2026-12-09: *the bubbles have a hard edge against the water. it's
abrupt. it should be subtle, faded, naturally, almost fractally.*

## Why the outline itself cannot answer it

The crust is cut where `foam_at` crosses `FOAM_EDGE`, walked between the
corners of a grid whose cells are 12.9 cm. The field's finest octave is 4.3
a metre, a wavelength of 23 cm against that grid's Nyquist of 26. There is
no detail left to find: a finer octave would alias rather than draw, and a
finer grid is what xanadu's spec 0205 measured at fifteen frames a second
against fifty four.

So the fade is what is actually at the edge of real foam, which is bubbles.
The mass thins, breaks into clumps, and ends in ones and twos floating free,
and each of those is a thing with an outline of its own at whatever size it
happens to be.

## Behavior

**The field is read signed now, by `foam_rising`.** This is the fault that
made the first build of this useless. Thickness is a smoothstep, so every
point in open water reads exactly nought however far from the foam it is,
and anything asking how near the shoreline it is gets the same answer at the
water's edge and in the middle of a clear channel. The loose bubbles asked,
and scattered themselves evenly over every open patch in the tub at one
density, which is dots on water and not a fringe.

`foam_at` reads `foam_rising` rather than working the field again, so the
fringe cannot come adrift from the shoreline it is fringing.

**Thinning, and gathered rather than sprinkled.** A bubble is kept where a
hash of its own place falls under how much foam is there, squared, times a
clump pattern a hand or two across. The band just inside the crust's edge is
nearly full, the water outside it holds a scatter, and further out there is
nothing. Nowhere is there a line.

**Plain, and not wearing the crust's face.** One of these is one bubble, and
the face is a picture of a hand's width of foam: laid on a 3 cm ball it puts
a dozen painted bubbles on a single one, which comes out as a berry. It
takes a glow from the crust instead, chosen to match: `SKIN_GLOW` times a
picture that averages about three quarters, so a plain ball carrying the
same glow comes out brighter than the sheet it broke off. At 0.86 the fringe
was blown out white discs on grey foam.

**Built when the crust is, not every frame.** Walking the grid for them
costs 1.9 ms, which is an eighth of a frame spent on the field the crust has
just walked itself. The crust only changes `FOAM_RATE` times a second, so
nothing under it can have changed faster.

## Acceptance criteria

- the loose bubbles thin out as they leave the crust — `spa::tests::the_loose_bubbles_thin_out_as_they_leave_the_crust`
- the crust still never stands higher than its rim — `spa::tests::the_crust_never_stands_higher_than_the_rim_it_sits_in`
- the water still comes up through the foam that is thin — `spa::tests::the_water_comes_up_through_the_foam_that_is_thin`
- the foam still heaps where the air comes up — `spa::tests::the_foam_heaps_where_the_air_comes_up`

## Out of scope

- **The crust's own outline, which is still a line.** What would fade it is
  drawing the crust in bands and giving each band its own alpha cut, so the
  sheet dissolves at texel scale over a hand's width rather than stopping.
  That needs a push in the engine carrying a glow and a cut together, which
  it has not got, and a mesh per band. Not done here.
