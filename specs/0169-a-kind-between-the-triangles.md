# 0169 A kind between the triangles

**Status:** implemented
**Date:** 2026-12-04

## Goal

The near ground takes its colour from the world map per fragment, so grass
runs into sand along the coastline the map draws rather than along the edges
of the triangles it happens to be built from.

## Why there is anything to fix

`land::land_over` gives a whole triangle one kind, off one sample at its
middle, and `land::ground_meshes` cuts the ball into one mesh per kind on
that answer. So a boundary between two kinds is a boundary between two
meshes, and its shape is the mesh's edge.

Spec 0160 fixed this for the sea, which is the whole ball under a per-fragment
cut off the map. Land against land kept the staircase, and under the building
it is not a staircase. The building stands on the ground ball's own pole,
where `world::ground_mesh`'s quads are at their most uneven: 271 metres out,
a quad is 41.7 m radial by 3.55 m tangential, a sliver 12 to 1. A sawtooth
cut into slivers that shape does not read as a coarse coast. It reads as
spikes.

Jake, with a clip taken from over the water: *there's still weird triangles*,
and then, on the picture: *no, the triangles on the ground*.

The thing that answers it was already bound to the draw. Spec 0162's
`land::blended` is the continuous version of the kind decision, it is what
`land::face` writes into the map, and the map was being read for its alpha
and its colour thrown away.

## Behavior

**The near ground's colour comes off the map.** The engine's spec 0134 makes
a mask tint as well as cut, so the picture already bound to this draw now
multiplies it. The map is read by direction, so the answer is per fragment
and the boundary is the map's.

**The draw's own tint is the grain's average undone.** `land::blended` is
built from `land::far_tone`, which is `tone` times `worn(grain)`: the grain's
average is already in the map. A grain drawn over that would carry its own
average twice and the ground would come out dark. So the tint is
`1 / worn(grain(kind))` and a fragment is `blended * grain / worn`, whose
average over a patch of one kind is `blended` exactly.

**So in the middle of a kind nothing moves.** Where a place is all grass,
`blended` is `tone(Grass) * worn(Turf)` and the tint cancels it to
`tone(Grass) * grain`, which is what the draw was before this. All that
changes is the boundary, which is the point.

**`land::worn` is public for it.** It was the map's own business; it is now
divided back out at the other end, and both ends have to name one number.

## Acceptance criteria

- The tint and the grain's average cancel, kind by kind, so a patch of one
  kind draws the colour it drew before the map tinted it. — `land::tests::the_near_ground_s_tint_undoes_the_grain_s_average`
- A mask tints as well as cuts, and a draw with no mask is unchanged. — `renderer::asked::a_mask_tints_and_no_mask_tints_by_one` in blitzkit

### Verified by hand

- `./stand -271.42 -1.34 2.63 0.21 -97.0 -28.7 654.6 --god --sky fair`, which
  is the pose Jake reported the spikes from. The sawtooth is gone and grass
  runs into sand as a gradient.
- `./stand -60 2 0 1.7 0 -25 654.6 --god --sky fair`, at walking height, for
  the other half: the grain survives the divide and the turf still reads as
  blades rather than as a flat colour.

## Out of scope

**The grain.** Only the colour is per fragment. The picture a fragment is
drawn with is still the mesh's, so the *pattern* still changes at a triangle
edge: a close look along a coast finds sand grain meeting grass grain on a
straight line even though the colour crossing it is smooth. A per-fragment
grain is two textures and a blend, and nobody has asked for it.

**The sliver quads.** `world::ground_mesh` is `MeshData::sphere` and its
quads near a pole are 12 to 1 under the building. This makes the shape of
them stop mattering for colour. It does not make them any better shaped, and
anything else that is decided per triangle up there is still decided on a
sliver.

**The far ground.** Past `land::MAPS_FROM` the world is already the map, per
spec 0150 and spec 0163. Untouched.
