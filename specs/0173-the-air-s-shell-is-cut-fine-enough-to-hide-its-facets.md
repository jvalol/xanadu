# 0173 The air's shell is cut fine enough to hide its facets

**Status:** implemented
**Date:** 2026-12-05

## Goal

The sphere the air is drawn on stands close enough to the sphere it is a
stand-in for that its own facets do not draw anything at the limb.

## Why there is anything to fix

The engine's spec 0122 draws the air as one shell and works the column out
from where the ray meets it. `AIR_ROUND` and `AIR_RINGS` stood at 64 by 32,
on the reasoning written beside them: there is no picture laid on the
shell, so nothing can show the facets.

Something can. At the limb the chord a ray cuts through the air is short
and running to nothing, so an error of ten metres in where the surface sits
is nothing against a planet 3,183 across and most of the answer there.

Seen from the moon's orbit it drew a ribbon outside the air, separated from
it by a band where the chord had collapsed early, with a sawtooth outer
edge that was this polygon. Jake saw it as a second rim and asked where it
came from.

**Three readings, and the first two were negative in the useful
direction.** Taking the cloud decks out with `--clouds none` moved 147,446
pixels across the planet's face and exactly 0 of the 27,000 in the patch
the ribbon is in, so no deck draws it. Taking the air out of the scene
altogether left bare stars in that patch, so the air draws it. Refining the
shell to 512 by 256 removed it and left the air's own band byte identical,
which is the shell's tessellation and nothing else.

Two other poses, a low orbit over the same world and the moon's orbit over
the home radius, were already clean at 64 by 32: 24 and 20 pixels off their
own fine reference, against 12,054 at the pose Jake was standing in. So
this was never going to be found by looking at a frame picked at random.

## Behaviour

`AIR_ROUND` is 128 and `AIR_RINGS` is 64.

Against a shell of 512 by 256 at Jake's frame, 128 by 64 leaves 6 pixels of
1,137,600 more than two levels off, worst 19. 64 by 32 left 12,054, worst
227.

It costs 24,612 triangles in a frame that already draws 12,323,935. Three
interleaved readings of `--cost` put the gpu at 3.51, 2.93 and 2.93 ms for
the fine shell against 3.45, 3.19 and 3.28 for the coarse one, which is to
say the change is inside the spread and the shell is not what the frame is
spending its time on.

## Acceptance criteria

- No triangle of the air's shell dips more than two per thousand of
  `air_up` below the sphere it stands for. —
  `garden::tests::the_air_s_shell_does_not_show_its_own_facets`

### Verified by hand

- The ribbon is gone from the frame it was found in.

      /Users/jake/Developer/blitzkit-project/target/release/xanadu --orbit \
        --seed 123124 --radius 213451 --day 40 --picture-to /tmp/limb.png \
        --picture-for 26

## Out of scope

**Making the shader right on a coarse shell.** The chord it computes is the
chord of a ball through the fragment, and on a facet the fragment is inside
the sphere. Handing it the shell's true radius would need a uniform, and
the engine's spec 0122 took the radius from the fragment on purpose so a
game can stack more than one shell without one. Cutting the mesh finer
costs a quarter of a per mille of the frame's triangles and needs no engine
change at all.

**Every other mesh in the arcade.** The clouds carry a picture and are cut
for that; the land is cut for its own relief. This is one number about one
shell, changed for one reason that only applies to a surface whose whole
job is where its edge is.

**Worlds of other sizes.** There is nothing to say. `air_up` is
`world::scaled(LAYERS[0].top)`, so the air's depth is the same share of
every world's radius, and the share this test holds is the facet's dip
over that depth. Both scale together and the reading is the same number on
a marble and on a gas giant. That is why the test holds a share and not a
count of metres.
