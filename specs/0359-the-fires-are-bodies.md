# 0359 The fires are bodies

**Status:** implemented
**Date:** 2026-12-26

## Goal

Jake, on the three cones in the chess room: *flames should get as much
attention as the clouds did. Volumetric, alive, flowing naturally,
thermodynamically accurate.*

## What was wrong

Every fire in this building was `cellar::flames`: three cone meshes of a
colour picked by eye, leaning a little as the clock moved. Spec 0007 built it
and spec 0358 reused it for the chess room on the argument that the building
should have one account of what a fire is. It was the right argument about
the wrong account.

## Behavior

**The engine's fire, from blitzkit spec 0166.** `Scene::push_flame` takes how
wide the burning bed is and how many kilowatts it gives, and marches a body:
the height, the puffing, the temperature at a height and the colour of that
temperature all come out of correlations measured on real fires.

**Two fires use it.** The chess room's, at 0.28 m and 20 kW, which stands half
a metre; and the cellar's, at 0.5 m and 120 kW, which stands a metre and fills
the surround of spec 0007. Both are a bed of logs with a fire standing on top
of them rather than a fire rising out of the floor beside them.

**The firebox got deeper for it.** The chess room's was 0.26 m front to back,
which is shallower than the box a half metre flame is marched in: the fire
would have stood out past the jambs. It is 0.46 now, with the breast standing
0.56 out of the wall, which is also a truer fireplace.

## Acceptance criteria

- The fire burns inside the firebox, which is deep enough to hold the box the
  engine marches it in.
  `chess::tests::the_firebox_holds_the_fire_that_is_marched_in_it`
- Every log and the foot of the flames is inside the firebox.
  `chess::tests::the_fire_is_in_the_firebox`

## What this does not do

**The village's hearths still burn cones.** A fire pushed at the engine has a
position and no up, and the village stands on a globe, so a cabin's fire a
kilometre out would burn toward the world's north rather than away from the
ground under it. `cellar::flames` is still there for them, which is two
accounts of a fire in one building until the engine's takes an up.

**A fire still lights nothing.** The lamp in the hearth is the game's, as it
was: `cellar::FIRE_COLOUR` at `FIRE_LIT` times the flicker, placed beside the
fire rather than read out of it.
