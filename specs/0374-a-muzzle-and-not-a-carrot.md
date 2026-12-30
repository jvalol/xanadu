# 0374 A muzzle and not a carrot

**Status:** implemented
**Date:** 2026-12-29

Still true. The muzzle is part of the knight's field since spec 0379 rather
than a sweep of its own, so what the criteria below measure is the piece's
own section rather than a muzzle's table.

## Goal

The knight's head reads as a head from close up, which is where spec 0373 now
lets you stand.

Four readings from Jake, leaning in on a black knight across the board, each
one a different fault in the same part:

1. *See from this angle the muzzle look like a baby carrot and needs work.*
2. *It seems misplaced or incomplete, like it's an attempt of the previous
   front protruding attempt at a face.*
3. *The length of the muzzle looks right but it attaches unnaturally to the
   face, there's a clear seam.*
4. *The reflections change abruptly on the sides, the top is looking okish.*

## Behavior

**The skull comes back and the muzzle owns the front.** Spec 0370 shaped the
muzzle against a render from the chair, where a knight is nine pixels. The
body's own sweep bulged forward to 15.8 mm at the brow, further forward than
the muzzle reached there, so the face was the body's bulge and the muzzle was
a wedge hanging off the lower front of it. The body's top is now 18.6 mm long
where it was 24.5 and its front sits at 7.8 mm where it sat at 15.8.
Everything forward of that is the muzzle.

**The muzzle comes out of the head over seven millimetres and not over two.**
It used to begin as a point at 51.5 mm up and reach its full section by 50.0,
so the curve where the two surfaces cross whipped round under the brow. It
now begins at 55.8, just under the poll, and is not full until 48.5. The same
crossing is a long slow line down the side of the face. That is reading
three.

**And its section is round rather than a ribbon.** This is reading four, and
it is the one that was not obvious. The rings are horizontal but the muzzle
runs down and forward at 40.5 degrees, so a ring's fore-and-aft measure is
not the muzzle's thickness: it is that thickness divided by the sine of the
angle. At 12.4 across and 11.7 fore and aft the muzzle was really 12.4 by
7.6, a flat ribbon with a tight roll along each edge, and a roll is where
shading breaks. At 10.2 by 15.2 it is 10.2 by 9.9, which is round, and the
light rolls round it instead.

**And the nose bridge is a face rather than an arc.** Jake, head on:
*the muzzle looks like it doesn't have a top.* From the front the muzzle's
outline is inside the skull's, so the only thing that can say it is there is
how the light sits on it, and an elliptical section hands the light one
smooth gradient from the brow to the chin. The half of each ring that faces
the nose is squared off now, which is a flat chord across the front with a
roll at each end, the shape a horse's nasal bone has. It helps and it does
not finish the job: see the note on the throat below.

**Forty-eight sides, as the bishop's mitre has had since spec 0372.** Sixteen
is plenty for a lathe, where every facet is the same facet.

**The throat is 8.4 mm** at its widest, against 11.5 in 0370. A muzzle with
depth in it reaches further back underneath than a cone did, so some of the
slot goes; the slot is there to be seen through rather than to be deep, and
this is well over the 6 mm the test asks for.

**The nose reaches 28.1 mm** against 31.5, so there is more room inside the
70 mm square than there was.

## Acceptance criteria

- The muzzle is at least 2.5 mm narrower than the head at every height they
  share. — `chess::tests::a_muzzle_grows_out_of_the_face`
- Its first ring is behind the skull's own front, so the crease starts below
  the brow. — `chess::tests::a_muzzle_starts_behind_the_brow`
- There is still air under the chin. —
  `chess::tests::the_knight_has_air_under_its_chin`
- The piece is still not a lathe at a height. —
  `chess::tests::a_knight_is_not_a_lathe`
- No part of the knight hangs over its square. —
  `chess::tests::a_set_is_six_shapes_cut_to_its_board`
- The flat drawing still carries the muzzle. —
  `chess::sight::the_drawn_knight_carries_its_muzzle_and_its_mane`

### Verified by hand

- It reads as a horse from both angles he sent. — run `./stand --go chess`,
  take the board with V and turn round a knight.

## What is still wrong, and is not geometry

**The throat fills with shadow acne seen head on.** Close up from the front
the slot under the chin draws as a nest of stepped arcs, which is what
really reads as the muzzle having no top: the face ends in a hole. It is not
the mesh. Rings along the muzzle went from 30 to 96 and the neck's from 30 to
72 and the arcs did not move a pixel, which is what says it: they are the
shadow map banding in a tight concave corner, not facets. Fixing it is a bias
or a resolution in the engine, or a shallower slot, and either is its own
spec.

## Out of scope

**One tube instead of two surfaces.** Tried, between readings three and four,
and thrown out: a neck and head swept along a path that bends over the poll
has no seam at all by construction, and Jake's answer was *it looks like a
macaroni noodle, the previous was better*. A bent tube of smoothly changing
section cannot have a skull and a muzzle that read as two things, which is
what a knight is.

**Taking `compute_normals` off the knight.** Also tried, on the theory that
averaging the faces round a vertex by its index leaves a crease where a
ring's two ends meet. Rendered both ways from one camera the two frames were
indistinguishable, so the theory was wrong and the change went back.

**Nostrils, a mouth and eyes.** Still, as in 0370. The nose is a flat face
and at this size that is a face and not a feature.

**Rings cut square to the muzzle rather than level.** They are level because
`silhouette` reads one height per sample, the same reason spec 0371 made the
ears' lean a slope rather than a rotation. A tilted ring has its own top and
bottom at different heights and the flat drawing would read a height that is
not the height. Making the section round is the fix that does not need them
tilted.
