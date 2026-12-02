# 0139 A tree far off

**Status:** implemented
**Date:** 2026-12-01

## Goal

A tree past a certain distance is drawn as the shape it reads as from
there, so that a field seen from a ring costs what it looks like rather
than what it is.

## Why there is anything to fix

Jake, riding the ring: *the orbit is stuttering*. Measured over a lap,
with the frame readout on and the air switched off to rule it out: the
mesh pass swings between 3.4 and 17.7 milliseconds and the triangle count
between 1.8 and 6.8 million, and the two move together. A 120 Hz frame
has 8.33 milliseconds, so the top of that swing misses it by better than
double and the bottom does not. That is what a stutter is.

**Every tree is drawn whole however far off it is.** Spec 0138 bounded the
field's reach by the horizon and baked the crowns per kind, which took the
count of instances down and left the count of triangles where it was: a
tree is about nine hundred of them, being its trunk, three or four hundred
of limbs and three to five hundred of crown, and from four hundred metres
up the horizon holds some twelve thousand trees.

**At that distance a tree is a lollipop.** It is a few pixels across. The
limbs are under the crown and thinner than a pixel, and the crown's
thirty-odd sprigs are one blob: what survives is a stem and a mass of
leaves, and the mass is what the tree is made of in the first place.
`garden::masses` already says where those are and how wide.

## Behavior

**A tree nearer than `field::DETAILED` is drawn as it was**: its trunk,
its limbs baked as one mesh, and its crown as one mesh a shade.

**A tree further off is a coarse trunk and one blob a mass.** The blob
stands at the mass's own middle and covers what that mass's ring of sprigs
covered. One mesh a kind, baked once, in the tree's own frame like the
crown is, so a far tree is two pushes rather than six and seventy to a
hundred triangles rather than eight hundred to twelve hundred. The trunk
is the same profile at four sides and three steps, since ten and fourteen
of them is two hundred and eighty triangles and at this distance a trunk
is a pixel or two wide.

**The blob is three quads, one in each plane**, and not the sprig's three
upright ones. Upright is right for a sprig, which is seen from under the
tree and is one of several that hide each other. Seen from above, which is
where this is for, three upright quads are three edges: the first build of
this used `sprig_mesh` and drew a wood of brown starfish from a hundred
metres up.

**And its picture is the leaf grown**, because one quad's cutout does not
compound and a clump's does. A mass is six to nine sprigs whose pictures
lie over each other; one quad carrying one picture at the picture's own
coverage is a sparse spray where the clump was a solid lump, and the first
build drew a wood of half bare poles. Raising the alpha does nothing,
these being cutouts inked a texel at a time with nothing at all between
two needles, which is what the second attempt did and why the wood came
back unchanged. What makes a thin mask cover more is spreading it.

**The distance is to the eye and not across the ground**, and so is
`field::sown`'s. That one thins the scatter with the square of the
distance so that what is drawn stays roughly constant however far the
ground runs, and it was measuring across the ground: from four hundred
metres up that calls the cell under your feet no distance at all and sows
it at full density, which is how twelve thousand trees came to be drawn
from a ring. Both questions take the true distance now, which on foot is
the same number.

**Its colour is the mean of the crown's shades**, not one of them. The
crown is four meshes because its sprigs carry four, which is a thing you
can see on a tree in front of you and not on a dot; picking the bucket
above the middle drew a wood brighter than the one it stood for.

## Acceptance criteria

- A far crown is one blob a mass, and a small fraction of the near
  crown's triangles. — `garden::tests::a_far_crown_is_one_blob_a_mass`
- And it covers what the clump of sprigs
  covered. — `garden::tests::a_far_crown_covers_what_the_clump_did`
- What is detailed is what is near the eye, which on the ground is
  everything in the wood and from a ring is
  nothing. — `field::tests::what_is_drawn_whole_is_what_is_near_the_eye`
- A blob faces all three ways and costs what the sprig it stands in for
  did. — `garden::tests::a_blob_covers_every_way_of_looking_at_it`
- A far leaf picture covers meaningfully more of its quad than the one it
  stands
  for. — `garden::tests::a_far_leaf_covers_more_than_the_one_it_stands_for`
- And the wood thins by how far the eye is, which from the air is further
  than it is across the
  ground. — `field::tests::the_wood_thins_with_how_far_the_eye_is`

**What it comes to**, five thousand frames of a lap for each measurement,
as the middle, the ninetieth and the worst of the mesh pass in
milliseconds against a 120 Hz frame's 8.33:

| | middle | 90th | worst |
| --- | --- | --- | --- |
| as it was | 4.93 | 8.18 | 16.34 |
| the sky without the cloud shell | 4.96 | 7.97 | 16.30 |
| without the stars | 4.46 | 7.94 | 15.02 |
| without the air | 4.40 | 7.96 | 15.81 |
| without the trees | 4.66 | 5.40 | 7.26 |
| with this | 4.82 | 5.44 | 8.84 |

**It was the trees and nothing else.** Taking the cloud shell, the stars
or the air out leaves the worst frame where it was; taking the trees out
collapses the whole distribution. The triangle count is flat across the
lap at around two million either way, so it was never geometry: six quads
a mass over the planet's disc, four times over, is the fill.

**And not the alpha either.** Drawn as solid colour with no cutout at all
the worst frame is 14.89, which is what says the cost is the fragments
rather than what is done to each.

The triangles are a third of what they were and the worst frame is close
to half, which is within sight of the budget where it was twice it.

### Verified by hand

- **A lap of the ring with the readout on**, which is where the swing was
  measured.
- **The wood from a hundred and twenty metres**, against the same frame
  drawn whole, which is what caught the starfish and the bare poles.

## Out of scope

**More than two levels.** A third would be one blob for a whole tree
rather than one a mass, which is the lever left if the wood is wanted
denser again: it would cut the fill about threefold without taking a
single tree out. Thinning does it in one line and is a fault being fixed
rather than a level being added, so it goes first.

**The cover.** Tufts, flowers and litter reach 22 metres and are gone from
a ring already.
