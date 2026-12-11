# 0214 — Light the tub for the size it is now

**Status:** implemented, and superseded in part by [0219](0219-sink-the-tub.md)
**Date:** 2026-12-09

## Goal

Light the tub's water and its shell, which have been lit for a tub 2.2
metres across since spec 0201 made it eighteen.

## Why there is anything to fix

Jake, 2026-12-09: *light the water and the shell.*

The shell was pure black from every view of it. Not dim: black. The tub
is the largest object in the room and nothing in the building put any
light on it.

Every number doing the lighting was set for the old tub, and three of
them said so in their own doc comments. `TUB_LAMPS_TILT`: *this holds
0.30 over 2.2*. `TUB_EDGE_ON`: *the water is 0.30 deep in a tub 2.2
across*. `tub_glow`: *the tub is 2.2 square, which is one lamp's worth*.
Spec 0201 took the tub to eighteen metres and 324 square metres of water
and left two lamps reaching 1.3 metres in it, with one more over the
middle reaching 2.4.

And the glow could never have lit the shell anyway. It sits over the
water, and a face pointing out of the tub points away from every lamp
inside it, whatever the range. Painted white and lit by nine of them the
shell still came back a dark teal barely off black, which is how that was
told apart from the range being short.

## Behavior

**The lamps in the walls** come from a spacing and not a count.
`TUB_LAMP_STEP`, 3.2 m, along the straight run of each wall, which is
`TUB - TUB_ROUND * 2` and is the part that is not a turned corner. Three
a side on this tub against one. `TUB_RANGE` goes 1.3 to 4.0, so they
pool rather than lighting three metres of an eighteen metre tub.

**The water's own glow** is a grid at `TUB_GLOW_STEP`, 9 m, reaching
`TUB_GLOW_RANGE` 7.0, where it was one lamp reaching 2.4 in a tub nine
metres from the middle to any wall.

**The shell gets its own light**, `spa::tub_wash`: a line under the
cap's oversail, outside the cedar, warm rather than the water's green,
since cedar is 0.43 of red against 0.16 of blue and lit by `SPA_GLOW` it
multiplies out to a dark olive. Under the lip and not at the foot,
because a lamp standing on the floor with nothing holding it is a bright
patch with no reason for it, which is a fault this room has made twice.

`TUB_STAVE` names the thickness of a stave wall, which `cedar` used to
work out locally. The wash has to stand clear of that face and the first
build of it read `TUB` alone, which is the water's width: every lamp
landed 8 cm inside the cedar.

## Acceptance criteria

- ~~the shell's light stands outside the cedar, where the water's own glow does not~~

  Struck, with `tub_wash` and its five constants and the test that held
  them, by [0219](0219-sink-the-tub.md) the same day. That spec put the tub
  below the floor, so the three metres of blank cedar this criterion was
  written to light stopped standing in the room. Nothing replaced it: there
  is no shell above ground to wash.

  The citation sat dead for two days because this spec said "done" rather
  than "implemented" and `check-specs` reads the one word.
- the lamps in the walls are a run derived from the tub, and none stands out in a turned corner — `spa::tests::every_tub_light_is_under_the_water_and_inside_the_shell`

## Out of scope

- The point light budget, which this takes from 3 over the engine's 128
  to 19 at the tub. The excess is dropped by distance over range squared,
  so what goes is never what you are standing next to.
- The crust reading as a lit flat sheet, and its bubbles not growing or
  popping, which is the rest of what Jake said in the same breath.
