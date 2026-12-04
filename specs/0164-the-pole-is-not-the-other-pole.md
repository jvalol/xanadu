# 0164 The pole is not the other pole

**Status:** implemented
**Date:** 2026-12-04

## Goal

The far ball reads the world map between the first row's middle and the
last one's, so neither pole is drawn with half of the other one in it.

## Why there is anything to fix

The engine samples every picture through one sampler, and that sampler
repeats on all three axes. That is right for a grain, which is cut to tile.
It is wrong for a map, where `v` is latitude and the two ends of it are the
two ends of the world.

`MeshData::sphere` hands the pole a `v` of nought, which lands exactly on
the seam between the map's first row and its last. A bilinear read there is
half of each. The first row of this world's map is 145,136,104, the sandy
ground the arcade stands on; the last is 223,227,233, the ice cap at the far
pole. So the ground under the building was drawn half ice: a pale blue-white
disc, one texel row across, which is 655 metres on a world 213 kilometres in
radius.

Jake, from 30 kilometres up: *there's a whitish dot in the lower middle
left.* It is at the building because the building stands on the pole.

Four things it is not, each switched off and looked at: the home cap, which
`land::homed` forces to grass within 320 metres and which the disc outlives;
the sea's draw, the disc being there with the sea off and gone with the land
off; the horizon's hills; and the pond. It is not the lamps either, being
there in full daylight.

## Behavior

**`world::far_ball` takes the map's row count and lays `v` between the
first row's middle and the last one's.** A pole reads the nearest row the
map actually holds, and nothing wraps, at any mip level: every `v` the ball
carries is inside the first and last rows of every level.

**`u` is untouched.** Longitude is periodic and the wrap there is the point.

**The sampler is untouched.** It is one sampler for every picture the engine
draws, and this is the only mesh in the building that wears a map.

## Acceptance criteria

- The ball never reads past either end of the map, and still spans it. —
  `world::tests::the_far_ball_never_reads_past_the_map`
- The far ball is still the ball at the world's own size, with a map rather
  than tiles on it. — `world::tests::the_far_ball_is_the_ball`

### Verified by hand

- `./stand 0 3000 0 3001.5 0 -88 653.1 --seed 123124 --radius 213451`, shot
  before and after. Before: a pale disc on the ground at the arcade, there
  by day and glowing by night. After: ground.
- `./stand -14993.50 29845.17 -10493.37 29846.72 8073.3 -35.1 2106.8 --seed
  123124 --radius 213451`, which is Jake's own pose. The dot is gone.

## Out of scope

**What the pole still reads.** The first row's middle is 328 metres from the
pole on this world, and everything inside that reads it, so the innermost
328 metres is one flat colour. That is what an equirectangular map can say
about a pole and no row count changes it. It is the colour of the ground
beside it now rather than the colour of the other hemisphere.

**The engine's one sampler.** Repeat on every axis is wrong for any map and
right for everything else the engine draws. A second sampler is an engine
change with a bind group behind it, and nothing else here needs one.

**The near ground.** Under `land::MAPS_FROM` the map is read by
`push_cut_wrapped`, which recovers the direction in the shader and takes the
alpha alone. Both poles are land in the alpha, so the same wrap is there and
draws nothing. Named here because it is the same fault and is not fixed.
