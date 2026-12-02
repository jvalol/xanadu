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

**A tree nearer than `field::DETAILED` is drawn whole**: its trunk,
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

**A tree past `field::LUMPED` has no parts at all.** One blob a mass is
the shape of a tree in the middle distance; past this the masses are a
pixel each and what they come to is one lump over the whole
crown, with no trunk under it, which is one push. What a far wood costs is
its fragments and a tree's blobs overlap each other heavily, so this is
about a third of the fill and takes no tree out of the wood.

**The distance is to the eye and not across the ground.** `field::sown`
thins by how far a cell is horizontally, which is the right question for a
wood you walk through; this one is a question about how big a thing looks,
which from four hundred metres up is a different number. The thinning was
tried on the true distance too and it works, taking the worst frame to
8.84: it was put back because it takes trees out of the wood, which the
lump does not, and Jake wanted the density.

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
- A lump is one blob over the whole crown and covers every blob it stands
  for. — `garden::tests::a_lump_is_one_blob_over_the_whole_crown`

**What it comes to**, five thousand frames of a lap for each measurement,
as the middle, the ninetieth and the worst of the mesh pass in
milliseconds against a 120 Hz frame's 8.33:

| | middle | 90th | worst | over 8.33 |
| --- | --- | --- | --- | --- |
| two levels | 4.93 | 8.18 | 16.34 | 10.0% |
| the sky without the cloud shell | 4.96 | 7.97 | 16.30 | |
| without the stars | 4.46 | 7.94 | 15.02 | |
| without the air | 4.40 | 7.96 | 15.81 | |
| without the trees at all | 4.66 | 5.40 | 7.26 | |
| two levels, the wood thinned | 4.82 | 5.44 | 8.84 | |
| three levels, the wood as it is | 4.77 | 5.31 | 10.18 | 0.3% |

**It was the trees and nothing else.** Taking the cloud shell, the stars
or the air out leaves the worst frame where it was; taking the trees out
collapses the whole distribution. The triangle count is flat across the
lap at around two million either way, so it was never geometry: six quads
a mass over the planet's disc, four times over, is the fill.

**And not the alpha either.** Drawn as solid colour with no cutout at all
the worst frame is 14.89, which is what says the cost is the fragments
rather than what is done to each.

The triangles are a third of what they were and one frame in three
hundred misses the budget where one in ten did.

**And the two distances are not alike**, which decided what they are.
Measured the same way, over a lap:

| `DETAILED`/`LUMPED` | middle | 90th | worst | over 8.33 |
| --- | --- | --- | --- | --- |
| 120/300 | 4.80 | 5.35 | 8.86 | 0.2% |
| 200/500 | 4.75 | 5.44 | 9.89 | 0.2% |
| 320/500 | 4.76 | 5.50 | 8.42 | 0.0% |
| 450/500 | 4.75 | 5.37 | 8.79 | 0.1% |
| 500/600 | 4.99 | 6.87 | 12.92 | 2.2% |
| 320/800 | 4.93 | 8.42 | 15.71 | 10.6% |
| 500/1400 | 5.03 | 9.08 | 18.68 | 13.6% |

`LUMPED` is the dear one and `DETAILED` is free. The ring stands 442
metres up, so every tree in that frame is past `DETAILED` however near it
is set, and what is actually being paid for is how many of them keep
seven blobs rather than one. So `DETAILED` went to 320 and `LUMPED` to
500, which is 0.0% over the budget: better than the 120 and 300 they
started at, and from the air hard to tell from a wood drawn whole.

### Verified by hand

- **A lap of the ring with the readout on**, which is where the swing was
  measured.
- **The wood from a hundred and twenty metres**, against the same frame
  drawn whole, which is what caught the starfish and the bare poles, and
  against a ladder of distances, which is what set them. Jake, on the
  first pair: *the top image looks better*. From that height the nearest
  tree in the frame was already at the cut, so nothing in it was drawn
  whole at all.

## Out of scope

**A fourth level.** What is left after the lump is one quad rather than
six, which wants a camera-facing billboard and so wants the engine, and
sixteen frames in five thousand do not ask for it.

**The cover.** Tufts, flowers and litter reach 22 metres and are gone from
a ring already.
