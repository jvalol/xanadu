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

**The distance is to the eye and not across the ground.** `field::sown`
thins by how far a cell is horizontally, which is the right question for a
wood you walk through and the wrong one from four hundred metres up, where
the cell under your feet is nothing away and half a kilometre off. This
one is the true distance.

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

**What it comes to**, six frames of a lap each way, with the readout on:
the triangle count was 1.8 to 6.8 million and is 1.8 to 2.1, and the mesh
pass was 3.4 to 14.0 milliseconds and is 3.7 to 13.0. The peak of the
triangles is a third of what it was. One frame in six is still over the
budget and no longer because of triangles, those being flat across the
lap: what is left is fill, and the air is not it, 4 steps of its integral
against 16 measuring 3.47 milliseconds of GPU against 3.49 at a fixed
pose.

### Verified by hand

- **A lap of the ring with the readout on**, which is where the swing was
  measured.
- **The wood from a hundred and twenty metres**, against the same frame
  drawn whole, which is what caught the starfish and the bare poles.

## Out of scope

**More than two levels.** A third would be a blob with no trunk, which is
worth having the day the two-level cut is not enough.

**The cover.** Tufts, flowers and litter reach 22 metres and are gone from
a ring already.
