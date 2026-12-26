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

**Every hearth uses it.** The chess room's, at 0.28 m and 20 kW, which stands
half a metre; the cellar's, at 0.5 m and 120 kW, which stands a metre and fills
the surround of spec 0007; and each of the six cabins', at 0.38 m and 40 kW on
the bed of coals. Each is a bed with a fire standing on top of it rather than a
fire rising out of the floor beside it.

**A cabin's burns out of its own floor.** The village stands a hundred metres
round the curve of the world from the building, so what is up in a cabin is
about a degree and a half off what is up in the hall. A fire is pushed with the
way out of the ground under it, which `village::rides` already works out for
everything else in the village, and the engine marches it against that rather
than against the world's own up.

**The firebox got deeper for it.** The chess room's was 0.26 m front to back,
which is shallower than the box a half metre flame is marched in: the fire
would have stood out past the jambs. It is 0.46 now, with the breast standing
0.56 out of the wall, which is also a truer fireplace.

## Acceptance criteria

- The fire burns inside the firebox, which is deep enough to hold the box the
  engine marches it in.
  `chess::tests::the_firebox_holds_the_fire_that_is_marched_in_it`
- Every cabin's hearth holds its own, the cabins not all being the same size.
  `cabin::tests::every_hearth_holds_the_fire_that_is_marched_in_it`
- Every log and the foot of the flames is inside the firebox.
  `chess::tests::the_fire_is_in_the_firebox`

## What this does not do

**Valhalla's hearth still burns cones.** It is three cone meshes of its own by
spec 0060, placed by `valhalla::flame_sits`, and the candles everywhere are the
same mesh at a smaller size. A candle is right as a cone. The hall's fire is
not, and it is the one fire left that is drawn rather than marched.

**`cellar::flames` is gone, and `aim::FIRE` with it.** Nothing drew the three
cones any more once the cabins stopped, so the function, `cabin::flame_at`
which placed them, and the colour they were painted all went. That last one
unsigns `aim.rs`.

**A fire still lights nothing.** The lamp in the hearth is the game's, as it
was: `cellar::FIRE_COLOUR` at `FIRE_LIT` times the flicker, placed beside the
fire rather than read out of it.
